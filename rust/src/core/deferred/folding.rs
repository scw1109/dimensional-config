//! Folding self-references into earlier assignment values.
//!
//! Derived from the Apache-2.0 licensed hocon-parser fork's
//! `resolver/fold_self_ref.rs` (Copyright 2026 1o1 Co. Ltd.).
use super::{Expression, Tree, Value};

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
) -> Option<Expression> {
    if !contains_self_ref(prior, key, true) {
        return Some(prior.clone());
    }
    if let (Expression::Substitution(sub), Some(old)) = (prior, old) {
        let path = reference_path(sub);
        if target(sub, key, true) && path.len() > key.len() {
            match navigate(old, &path[key.len()..]) {
                Navigation::Missing if sub.optional => return Some(old.clone()),
                Navigation::Found(Expression::Object(top)) => {
                    if let Expression::Object(base) = old {
                        return Some(Expression::Object(merge_prior_layers(base, &top)));
                    }
                }
                _ => {}
            }
        }
    }
    fold(prior, key, old, true)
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
        } => Some(Expression::Concat {
            nodes: nodes
                .iter()
                .map(|node| fold(node, key, old, allow_prefix))
                .collect::<Option<_>>()?,
            separators: separators.clone(),
            line: *line,
            column: *column,
        }),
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
        let folded = fold_or_skip_prior(&expression, &key, None).unwrap();
        assert!(
            matches!(folded, Expression::Array(values) if matches!(&values[0], Expression::Substitution(s) if s.known_absent))
        );
        assert!(fold_or_skip_prior(
            &Expression::Array(vec![substitution(&["x"], false)]),
            &key,
            None
        )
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
            fold_or_skip_prior(&expression, &key, None),
            Some(expression)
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
                root: higher.root.clone().with_fallback(lower.root.clone()),
            }
            .resolve_core_with_env(&HashMap::new())
            .unwrap();
            let merged = hocon::resolver::merge_unresolved(
                super::super::to_vendor_tree(&higher.root).unwrap(),
                super::super::to_vendor_tree(&lower.root).unwrap(),
            );
            let env = HashMap::new();
            let vendor = hocon::resolver::resolve_tree(
                merged,
                &hocon::resolver::InternalResolveOptions::new(env),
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
            root: higher.root.clone().with_fallback(lower.root.clone()),
        }
        .resolve_core_with_env(&HashMap::new())
        .unwrap();
        let merged = hocon::resolver::merge_unresolved(
            super::super::to_vendor_tree(&higher.root).unwrap(),
            super::super::to_vendor_tree(&lower.root).unwrap(),
        );
        let vendor = hocon::resolver::resolve_tree(
            merged,
            &hocon::resolver::InternalResolveOptions::new(HashMap::new()),
        )
        .unwrap();
        assert_eq!(
            Value::Object(core.root().clone()),
            crate::core::convert_value(&vendor).unwrap()
        );
    }
}
