//! Folding self-references into earlier assignment values.
//!
//! Derived from the Apache-2.0 licensed hocon-parser fork's
//! `resolver/fold_self_ref.rs` (Copyright 2026 1o1 Co. Ltd.).
use super::{Error, Expression, Tree, Value};

const MAX_SELF_REF_CHAIN_DEPTH: usize = 1000;

fn depth_bound(value: &Expression, replacement_depth: usize, key: Option<&[String]>) -> usize {
    let mut pending = vec![(value, 1usize, false)];
    let mut deepest = 0;
    while let Some((node, depth, inside_object)) = pending.pop() {
        if let (Some(key), Expression::Substitution(sub)) = (key, node) {
            if target(sub, key, !inside_object) {
                deepest = deepest.max(depth.saturating_sub(1).saturating_add(replacement_depth));
                continue;
            }
        }
        deepest = deepest.max(depth);
        match node {
            Expression::Concat { nodes, .. } | Expression::Array(nodes) => {
                pending.extend(nodes.iter().map(|node| (node, depth + 1, inside_object)));
            }
            Expression::Object(tree) => {
                pending.extend(tree.fields.iter().map(|(_, node)| (node, depth + 1, true)));
            }
            _ => {}
        }
    }
    deepest
}

fn check_fold_depth(
    value: &Expression,
    key: &[String],
    old: Option<&Expression>,
) -> Result<(), Error> {
    if let Some(old) = old {
        let old_depth = depth_bound(old, 0, None);
        if depth_bound(value, old_depth, Some(key)) > MAX_SELF_REF_CHAIN_DEPTH {
            return Err(Error(format!(
                "self-referential value too deep to resolve: {}",
                key.join(".")
            )));
        }
    }
    Ok(())
}

enum Navigation {
    Found(Expression),
    Missing,
    Unnavigable,
}

fn navigate(value: &Expression, path: &[String]) -> Navigation {
    if path.is_empty() {
        return Navigation::Found(value.clone());
    }
    match value {
        Expression::Object(tree) => match tree.fields.iter().find(|(key, _)| key == &path[0]) {
            Some((_, value)) => navigate(value, &path[1..]),
            None => Navigation::Missing,
        },
        Expression::Value(Value::Object(object)) => match object.get(&path[0]) {
            Some(value) => navigate(&Expression::Value(value.clone()), &path[1..]),
            None => Navigation::Missing,
        },
        Expression::Substitution(_) | Expression::Concat { .. } => Navigation::Unnavigable,
        _ => Navigation::Missing,
    }
}

fn reference_path(sub: &super::Substitution) -> Vec<String> {
    sub.segments
        .iter()
        .map(|segment| segment.text.clone())
        .collect()
}

fn target(sub: &super::Substitution, key: &[String], allow_prefix: bool) -> bool {
    let path = reference_path(sub);
    !sub.known_absent
        && (path == key || (allow_prefix && path.len() > key.len() && path.starts_with(key)))
}

pub(super) fn contains_self_ref(value: &Expression, key: &[String], allow_prefix: bool) -> bool {
    match value {
        Expression::Substitution(sub) => target(sub, key, allow_prefix),
        Expression::Concat { nodes, .. } | Expression::Array(nodes) => nodes
            .iter()
            .any(|value| contains_self_ref(value, key, allow_prefix)),
        Expression::Object(tree) => tree
            .fields
            .iter()
            .any(|(_, value)| contains_self_ref(value, key, false)),
        Expression::Value(_) => false,
    }
}

/// Fold a prior assignment against its older value, or skip an unusable prior.
pub(super) fn fold_or_skip_prior(
    prior: &Expression,
    key: &[String],
    old: Option<&Expression>,
) -> Result<Option<Expression>, Error> {
    check_fold_depth(prior, key, old)?;
    if !contains_self_ref(prior, key, true) {
        return Ok(Some(prior.clone()));
    }
    if let (Expression::Substitution(sub), Some(old)) = (prior, old) {
        let path = reference_path(sub);
        if target(sub, key, true) && path.len() > key.len() {
            match navigate(old, &path[key.len()..]) {
                Navigation::Missing if sub.optional => return Ok(Some(old.clone())),
                Navigation::Found(Expression::Object(top)) => {
                    if let Expression::Object(base) = old {
                        return Ok(Some(Expression::Object(merge_prior_layers(base, &top))));
                    }
                }
                _ => {}
            }
        }
    }
    Ok(fold(prior, key, old, true))
}

fn merge_prior_layers(base: &Tree, top: &Tree) -> Tree {
    let mut result = base.clone();
    for (key, value) in &top.fields {
        let replacement = match (result.fields.iter().find(|(k, _)| k == key), value) {
            (Some((_, Expression::Object(base))), Expression::Object(top)) => {
                Expression::Object(merge_prior_layers(base, top))
            }
            _ => value.clone(),
        };
        super::put(&mut result.fields, key.clone(), replacement);
    }
    for (key, value) in &top.prior_values {
        super::put(&mut result.prior_values, key.clone(), value.clone());
    }
    result.reset_keys.extend(top.reset_keys.iter().cloned());
    result
}

pub(super) fn fold_nested_self_refs(value: &Expression, prefix: &[String]) -> Expression {
    let Expression::Object(tree) = value else {
        return value.clone();
    };
    let mut result = tree.clone();
    for (key, field) in &mut result.fields {
        let mut path = prefix.to_vec();
        path.push(key.clone());
        let nested = fold_nested_self_refs(field, &path);
        *field = if contains_self_ref(&nested, &path, true) {
            match tree.prior_values.iter().find(|(name, _)| name == key) {
                Some((_, prior)) => {
                    let prior = fold_nested_self_refs(prior, &path);
                    fold(&nested, &path, Some(&prior), true).unwrap_or(nested)
                }
                None => nested,
            }
        } else {
            nested
        };
    }
    Expression::Object(result)
}

fn fold(
    value: &Expression,
    key: &[String],
    old: Option<&Expression>,
    allow_prefix: bool,
) -> Option<Expression> {
    match value {
        Expression::Substitution(sub) if target(sub, key, allow_prefix) => match old {
            Some(old) => {
                let path = reference_path(sub);
                if path == key {
                    Some(old.clone())
                } else {
                    match navigate(old, &path[key.len()..]) {
                        Navigation::Found(value) => Some(value),
                        Navigation::Unnavigable => Some(value.clone()),
                        Navigation::Missing => {
                            let mut sub = sub.clone();
                            sub.known_absent = true;
                            Some(Expression::Substitution(sub))
                        }
                    }
                }
            }
            None if sub.optional => {
                let mut sub = sub.clone();
                sub.known_absent = true;
                Some(Expression::Substitution(sub))
            }
            None => None,
        },
        Expression::Concat {
            nodes,
            separators,
            line,
            column,
        } => {
            if let (
                Some(Expression::Substitution(first)),
                Some(Expression::Concat {
                    nodes: old_nodes,
                    separators: old_separators,
                    ..
                }),
            ) = (nodes.first(), old)
            {
                if target(first, key, false) && splice_keeps_mode(old_nodes, &nodes[1..]) {
                    let mut combined = old_nodes.clone();
                    combined.extend(
                        nodes[1..]
                            .iter()
                            .map(|node| fold(node, key, old, allow_prefix))
                            .collect::<Option<Vec<_>>>()?,
                    );
                    let mut flags = (0..old_nodes.len())
                        .map(|i| old_separators.get(i).copied().unwrap_or(false))
                        .collect::<Vec<_>>();
                    flags.extend(
                        (1..nodes.len()).map(|i| separators.get(i).copied().unwrap_or(false)),
                    );
                    return Some(Expression::Concat {
                        nodes: combined,
                        separators: flags,
                        line: *line,
                        column: *column,
                    });
                }
            }
            Some(Expression::Concat {
                nodes: nodes
                    .iter()
                    .map(|node| fold(node, key, old, allow_prefix))
                    .collect::<Option<_>>()?,
                separators: separators.clone(),
                line: *line,
                column: *column,
            })
        }
        Expression::Array(nodes) => Some(Expression::Array(
            nodes
                .iter()
                .map(|node| fold(node, key, old, allow_prefix))
                .collect::<Option<_>>()?,
        )),
        Expression::Object(tree) => {
            let mut result = tree.clone();
            for (_, value) in &mut result.fields {
                *value = fold(value, key, old, false)?;
            }
            Some(Expression::Object(result))
        }
        _ => Some(value.clone()),
    }
}

fn splice_keeps_mode(replacement: &[Expression], rest: &[Expression]) -> bool {
    replacement.iter().any(|node| {
        matches!(
            node,
            Expression::Array(_)
                | Expression::Object(_)
                | Expression::Value(Value::Array(_) | Value::Object(_))
        )
    }) || rest.iter().all(|node| {
        matches!(
            node,
            Expression::Value(Value::Null | Value::Bool(_) | Value::Number(_) | Value::String(_))
        )
    })
}

pub(super) fn fold_known_absent(
    value: &Expression,
    key: &[String],
    replacement: &Expression,
) -> Result<Expression, Error> {
    let replacement_depth = depth_bound(replacement, 0, None);
    let mut pending = vec![(value, 1usize)];
    while let Some((node, depth)) = pending.pop() {
        match node {
            Expression::Substitution(sub) if sub.known_absent && reference_path(sub) == key => {
                if depth.saturating_sub(1).saturating_add(replacement_depth)
                    > MAX_SELF_REF_CHAIN_DEPTH
                {
                    return Err(Error(format!(
                        "self-referential value too deep to resolve: {}",
                        key.join(".")
                    )));
                }
            }
            Expression::Concat { nodes, .. } | Expression::Array(nodes) => {
                pending.extend(nodes.iter().map(|node| (node, depth + 1)))
            }
            Expression::Object(tree) => {
                pending.extend(tree.fields.iter().map(|(_, value)| (value, depth + 1)))
            }
            _ => {}
        }
    }
    Ok(fold_known_absent_inner(value, key, replacement))
}

fn fold_known_absent_inner(
    value: &Expression,
    key: &[String],
    replacement: &Expression,
) -> Expression {
    match value {
        Expression::Substitution(sub) if sub.known_absent && reference_path(sub) == key => {
            replacement.clone()
        }
        Expression::Concat {
            nodes,
            separators,
            line,
            column,
        } => {
            if let (
                Some(Expression::Substitution(first)),
                Expression::Concat {
                    nodes: old_nodes,
                    separators: old_flags,
                    ..
                },
            ) = (nodes.first(), replacement)
            {
                if first.known_absent
                    && reference_path(first) == key
                    && splice_keeps_mode(old_nodes, &nodes[1..])
                {
                    let mut combined = old_nodes.clone();
                    combined.extend(
                        nodes[1..]
                            .iter()
                            .map(|node| fold_known_absent_inner(node, key, replacement)),
                    );
                    let mut flags = (0..old_nodes.len())
                        .map(|i| old_flags.get(i).copied().unwrap_or(false))
                        .collect::<Vec<_>>();
                    flags.extend(
                        (1..nodes.len()).map(|i| separators.get(i).copied().unwrap_or(false)),
                    );
                    return Expression::Concat {
                        nodes: combined,
                        separators: flags,
                        line: *line,
                        column: *column,
                    };
                }
            }
            Expression::Concat {
                nodes: nodes
                    .iter()
                    .map(|node| fold_known_absent_inner(node, key, replacement))
                    .collect(),
                separators: separators.clone(),
                line: *line,
                column: *column,
            }
        }
        Expression::Array(nodes) => Expression::Array(
            nodes
                .iter()
                .map(|node| fold_known_absent_inner(node, key, replacement))
                .collect(),
        ),
        Expression::Object(tree) => {
            let mut tree = tree.clone();
            for (_, value) in &mut tree.fields {
                *value = fold_known_absent_inner(value, key, replacement);
            }
            Expression::Object(tree)
        }
        _ => value.clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::deferred::{Segment, Substitution};

    fn substitution(path: &[&str], optional: bool) -> Expression {
        Expression::Substitution(Substitution {
            segments: path
                .iter()
                .map(|text| Segment {
                    text: (*text).into(),
                    line: 1,
                    column: 1,
                })
                .collect(),
            optional,
            known_absent: false,
            list_suffix: false,
            line: 1,
            column: 1,
            prefix_len: 0,
        })
    }

    #[test]
    fn no_old_folds_optional_and_rejects_required_nested_references() {
        let key = vec!["x".into()];
        let expression = Expression::Array(vec![substitution(&["x"], true)]);
        let folded = fold_or_skip_prior(&expression, &key, None)
            .unwrap()
            .unwrap();
        assert!(
            matches!(folded, Expression::Array(values) if matches!(&values[0], Expression::Substitution(s) if s.known_absent))
        );
        assert!(fold_or_skip_prior(
            &Expression::Array(vec![substitution(&["x"], false)]),
            &key,
            None
        )
        .unwrap()
        .is_none());
    }

    #[test]
    fn object_interior_prefix_is_not_a_self_reference() {
        let key = vec!["x".into()];
        let expression = Expression::Object(Tree {
            fields: vec![("child".into(), substitution(&["x", "sibling"], false))],
            ..Tree::default()
        });
        assert_eq!(
            fold_or_skip_prior(&expression, &key, None).unwrap(),
            Some(expression)
        );
    }

    #[test]
    fn append_chain_splices_without_nesting() {
        let key = vec!["x".into()];
        let piece = Expression::Concat {
            nodes: vec![
                substitution(&["x"], true),
                Expression::Value(Value::Array(vec![Value::String("v".into())])),
            ],
            separators: vec![false, false],
            line: 1,
            column: 1,
        };
        let mut prior = fold_or_skip_prior(&piece, &key, None).unwrap().unwrap();
        for _ in 0..100 {
            prior = fold_or_skip_prior(&piece, &key, Some(&prior))
                .unwrap()
                .unwrap();
        }
        assert!(
            matches!(prior, Expression::Concat { nodes, .. } if nodes.len() == 102 && !nodes.iter().any(|node| matches!(node, Expression::Concat { .. })))
        );
    }

    #[test]
    fn fold_rejects_depth_beyond_vendor_limit() {
        let key = vec!["x".into()];
        let mut old = Expression::Value(Value::Null);
        for _ in 0..MAX_SELF_REF_CHAIN_DEPTH {
            old = Expression::Array(vec![old]);
        }
        let expression = Expression::Array(vec![substitution(&["x"], false)]);
        assert!(fold_or_skip_prior(&expression, &key, Some(&old)).is_err());
        assert!(fold_or_skip_prior(&Expression::Value(Value::Null), &key, Some(&old)).is_ok());
    }

    #[test]
    fn nested_fields_use_their_own_prior_history() {
        let input = Expression::Object(Tree {
            fields: vec![(
                "inner".into(),
                Expression::Object(Tree {
                    fields: vec![(
                        "x".into(),
                        Expression::Array(vec![substitution(&["inner", "x"], false)]),
                    )],
                    prior_values: vec![(
                        "x".into(),
                        Expression::Value(Value::String("old".into())),
                    )],
                    ..Tree::default()
                }),
            )],
            ..Tree::default()
        });
        let folded = fold_nested_self_refs(&input, &[]);
        assert!(matches!(folded, Expression::Object(root)
            if matches!(&root.fields[0].1, Expression::Object(inner)
                if matches!(&inner.fields[0].1, Expression::Array(nodes)
                    if nodes == &vec![Expression::Value(Value::String("old".into()))]))));
    }

    #[test]
    fn mixed_concat_is_not_spliced_when_separator_mode_changes() {
        let key = vec!["x".into()];
        let old = Expression::Concat {
            nodes: vec![
                substitution(&["missing"], true),
                Expression::Value(Value::String(" ".into())),
                substitution(&["other"], true),
            ],
            separators: vec![false, true, false],
            line: 1,
            column: 1,
        };
        let next = Expression::Concat {
            nodes: vec![
                substitution(&["x"], true),
                Expression::Value(Value::Array(vec![Value::Number("1".into())])),
            ],
            separators: vec![false, false],
            line: 1,
            column: 1,
        };
        assert!(
            matches!(fold_or_skip_prior(&next, &key, Some(&old)).unwrap().unwrap(),
            Expression::Concat { nodes, .. } if matches!(&nodes[0], Expression::Concat { .. }))
        );
    }

    #[test]
    fn standalone_prefix_object_merges_layers_and_history() {
        let child = Tree {
            fields: vec![("b".into(), Expression::Value(Value::Number("2".into())))],
            prior_values: vec![("b".into(), Expression::Value(Value::Number("1".into())))],
            reset_keys: ["b".into()].into_iter().collect(),
        };
        let base = Tree {
            fields: vec![
                ("a".into(), Expression::Value(Value::Number("1".into()))),
                ("child".into(), Expression::Object(child)),
            ],
            ..Tree::default()
        };
        let folded = fold_or_skip_prior(
            &substitution(&["x", "child"], false),
            &["x".into()],
            Some(&Expression::Object(base)),
        )
        .unwrap()
        .unwrap();
        assert!(matches!(folded, Expression::Object(tree)
            if tree.fields.iter().any(|(k, _)| k == "a")
                && tree.fields.iter().any(|(k, _)| k == "b")
                && tree.prior_values.iter().any(|(k, _)| k == "b")
                && tree.reset_keys.contains("b")));
    }

    #[test]
    fn fallback_fold_matches_vendor_for_nested_and_reset_cases() {
        use crate::core::deferred::DeferredConfig;
        use std::collections::HashMap;
        let cases = [
            ("items += upper", "items += lower"),
            (
                "items += upper",
                "items=[old]\nitems=[reset]\nitems += lower",
            ),
            ("upper=1\nshared { upper=2 }", "lower=3\nshared { lower=4 }"),
        ];
        for (higher, lower) in cases {
            let higher = DeferredConfig::parse(higher).unwrap();
            let lower = DeferredConfig::parse(lower).unwrap();
            let actual = DeferredConfig {
                root: higher
                    .root
                    .clone()
                    .with_fallback(lower.root.clone())
                    .unwrap(),
            }
            .resolve_core_with_env(&HashMap::new())
            .unwrap();
            let merged = crate::hocon::resolver::merge_unresolved(
                super::super::to_vendor_tree(&higher.root).unwrap(),
                super::super::to_vendor_tree(&lower.root).unwrap(),
            );
            let env = HashMap::new();
            let vendor = crate::hocon::resolver::resolve_tree(
                merged,
                &crate::hocon::resolver::InternalResolveOptions::new(env),
            )
            .unwrap();
            let expected = crate::core::convert_value(&vendor).unwrap();
            assert_eq!(
                Value::Object(actual.root().clone()),
                expected,
                "{higher:?} {lower:?}"
            );
        }
    }

    #[test]
    fn nested_fallback_history_matches_vendor_resolver() {
        use crate::core::deferred::DeferredConfig;
        use std::collections::HashMap;
        let higher = DeferredConfig::parse("nested { items += upper }").unwrap();
        let lower = DeferredConfig::parse("nested { items += lower }").unwrap();
        let core = DeferredConfig {
            root: higher
                .root
                .clone()
                .with_fallback(lower.root.clone())
                .unwrap(),
        }
        .resolve_core_with_env(&HashMap::new())
        .unwrap();
        let merged = crate::hocon::resolver::merge_unresolved(
            super::super::to_vendor_tree(&higher.root).unwrap(),
            super::super::to_vendor_tree(&lower.root).unwrap(),
        );
        let vendor = crate::hocon::resolver::resolve_tree(
            merged,
            &crate::hocon::resolver::InternalResolveOptions::new(HashMap::new()),
        )
        .unwrap();
        assert_eq!(
            Value::Object(core.root().clone()),
            crate::core::convert_value(&vendor).unwrap()
        );
    }
}
