//! Lossless deferred HOCON tree extraction.
//!
//! Parsing and the compatibility resolver use the HOCON adapter. The intervening
//! tree is owned by this crate and does not expose parser types; the separate
//! core resolver is experimental and does not yet provide full compatibility.

use super::{Config, Error, Object, Value};
use std::collections::{HashMap, HashSet};
use std::path::Path;

mod builder;
mod folding;
mod resolver;

/// One path segment and its source location.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Segment {
    /// Literal segment text.
    pub text: String,
    /// One-based source line.
    pub line: usize,
    /// One-based source column.
    pub column: usize,
}

/// A substitution in a deferred tree.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Substitution {
    /// Literal reference path.
    pub segments: Vec<Segment>,
    /// Whether absence is permitted.
    pub optional: bool,
    /// Marker for an absent folded self-reference.
    pub known_absent: bool,
    /// Whether environment list expansion was requested.
    pub list_suffix: bool,
    /// One-based source line.
    pub line: usize,
    /// One-based source column.
    pub column: usize,
    /// Original include prefix length.
    pub prefix_len: usize,
}

/// A deferred expression.
#[derive(Clone, Debug, PartialEq)]
pub enum Expression {
    /// Already resolved value.
    Value(Value),
    /// A reference to another path or environment variable.
    Substitution(Substitution),
    /// Adjacent expressions and parser-generated separator markers.
    Concat {
        /// Ordered component expressions.
        nodes: Vec<Expression>,
        /// Whether each component is a synthetic separator.
        separators: Vec<bool>,
        /// One-based source line.
        line: usize,
        /// One-based source column.
        column: usize,
    },
    /// Nested object with its own assignment history.
    Object(Tree),
    /// Array containing deferred expressions.
    Array(Vec<Expression>),
}

/// An ordered object and the history needed for self-references and merges.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Tree {
    /// Current fields in insertion order.
    pub fields: Vec<(String, Expression)>,
    /// Previous assignment for each key, when present.
    pub prior_values: Vec<(String, Expression)>,
    /// Keys reset by an explicit assignment.
    pub reset_keys: HashSet<String>,
}

/// A configuration whose substitutions have not necessarily been resolved.
#[derive(Clone, Debug, PartialEq)]
pub struct DeferredConfig {
    /// Root expression tree and assignment history.
    pub root: Tree,
}

impl DeferredConfig {
    pub(crate) fn from_resolved(config: &Config) -> Self {
        fn build(object: &Object) -> Tree {
            Tree {
                fields: object
                    .iter()
                    .map(|(key, value)| {
                        let expression = match value {
                            Value::Object(object) => Expression::Object(build(object)),
                            _ => Expression::Value(value.clone()),
                        };
                        (key.to_owned(), expression)
                    })
                    .collect(),
                ..Tree::default()
            }
        }
        Self {
            root: build(config.root()),
        }
    }

    pub(crate) fn projection(&self) -> Config {
        Config::new(project_tree(&self.root))
    }

    pub(crate) fn without(&self, path: &[String]) -> Self {
        let mut result = self.clone();
        result.root.remove(path);
        result
    }

    pub(crate) fn copy_to(
        &self,
        source: &[String],
        target: &Self,
        destination: &[String],
    ) -> Result<Self, Error> {
        let (value, prior, reset) = self
            .root
            .find(source)
            .ok_or_else(|| Error("missing source path".into()))?;
        let mut result = target.clone();
        result
            .root
            .insert(destination, value.clone(), prior.cloned(), reset);
        Ok(result)
    }

    pub(crate) fn get_owned(&self, path: &[String]) -> Option<Value> {
        fn convert(expression: &Expression) -> Option<Value> {
            match expression {
                Expression::Value(value) => Some(value.clone()),
                Expression::Array(values) => Some(Value::Array(
                    values.iter().map(convert).collect::<Option<_>>()?,
                )),
                Expression::Object(tree) => {
                    let mut object = Object::new();
                    for (key, value) in &tree.fields {
                        object.insert(key.clone(), convert(value)?);
                    }
                    Some(Value::Object(object))
                }
                _ => None,
            }
        }
        fn lookup(tree: &Tree, path: &[String]) -> Option<Value> {
            let (key, rest) = path.split_first()?;
            let expression = &tree.fields.iter().find(|(name, _)| name == key)?.1;
            if rest.is_empty() {
                return convert(expression);
            }
            match expression {
                Expression::Object(child) => lookup(child, rest),
                Expression::Value(Value::Object(object)) => {
                    let mut current = object.get(&rest[0])?;
                    for key in &rest[1..] {
                        current = match current {
                            Value::Object(object) => object.get(key)?,
                            _ => return None,
                        };
                    }
                    Some(current.clone())
                }
                _ => None,
            }
        }
        lookup(&self.root, path)
    }

    pub(crate) fn contains_path(&self, path: &[String]) -> bool {
        self.get_owned(path)
            .is_some_and(|value| !matches!(value, Value::Null))
            || self
                .root
                .find(path)
                .is_some_and(|(value, _, _)| !matches!(value, Expression::Value(Value::Null)))
    }

    pub(crate) fn subtree(&self, path: &[String]) -> Option<Self> {
        match self.root.find(path).map(|entry| entry.0) {
            Some(Expression::Object(tree)) => Some(Self { root: tree.clone() }),
            Some(Expression::Value(Value::Object(object))) => {
                Some(Self::from_resolved(&Config::new(object.clone())))
            }
            _ => match self.get_owned(path)? {
                Value::Object(object) => Some(Self::from_resolved(&Config::new(object))),
                _ => None,
            },
        }
    }

    pub(crate) fn is_resolved(&self) -> bool {
        fn expr(expression: &Expression) -> bool {
            match expression {
                Expression::Substitution(_) | Expression::Concat { .. } => false,
                Expression::Array(values) => values.iter().all(expr),
                Expression::Object(tree) => tree.fields.iter().all(|(_, value)| expr(value)),
                Expression::Value(_) => true,
            }
        }
        self.root.fields.iter().all(|(_, value)| expr(value))
    }

    /// Parse HOCON syntax using the experimental owned assignment builder.
    ///
    /// Full assignment-history and include-relative substitution parity with
    /// [`Self::parse`] has not yet been established.
    pub fn parse_owned(input: &str) -> Result<Self, Error> {
        builder::parse_text(input, None)
    }

    /// Parse a file using the experimental owned assignment builder.
    pub fn parse_file_owned(path: &Path) -> Result<Self, Error> {
        builder::parse_file(path)
    }

    /// Apply an assignment to an owned deferred tree.
    ///
    /// This experimental builder accepts literal path segments and an already
    /// constructed expression. Include expansion uses the owned merge operation.
    /// On error the original tree is left unchanged.
    pub fn assign(&mut self, path: &[String], value: Expression) -> Result<(), Error> {
        if path.is_empty() {
            return Err(Error("assignment path is empty".into()));
        }
        let mut root = self.root.clone();
        root.assign_at(path, &[], value)?;
        self.root = root;
        Ok(())
    }

    /// Resolve directly on the owned tree using the experimental core resolver.
    ///
    /// Full equivalence with the adapter resolver for general HOCON
    /// configurations has not yet been established.
    pub fn resolve_core(&self) -> Result<Config, Error> {
        let env = std::env::vars_os()
            .filter_map(|(key, value)| Some((key.into_string().ok()?, value.into_string().ok()?)))
            .collect();
        resolver::resolve(&self.root, &env)
    }

    /// Resolve with an explicit environment map rather than the process environment.
    pub fn resolve_core_with_env(&self, env: &HashMap<String, String>) -> Result<Config, Error> {
        resolver::resolve(&self.root, env)
    }

    /// Parse HOCON without resolving substitutions.
    pub fn parse(input: &str) -> Result<Self, Error> {
        let options = hocon::ParseOptions::defaults().with_resolve_substitutions(false);
        let parsed = hocon::parse_string_with_options(input, options)
            .map_err(|error| Error(error.to_string()))?;
        Ok(Self {
            root: from_vendor_tree(parsed.snapshot_deferred_tree())?,
        })
    }

    /// Parse a HOCON file and its relative includes without resolving.
    pub fn parse_file(path: &Path) -> Result<Self, Error> {
        let options = hocon::ParseOptions::defaults().with_resolve_substitutions(false);
        let parsed = hocon::parse_file_with_options(path, options)
            .map_err(|error| Error(error.to_string()))?;
        Ok(Self {
            root: from_vendor_tree(parsed.snapshot_deferred_tree())?,
        })
    }

    /// Select dimension leaves on the owned deferred tree before resolution.
    ///
    /// Some HOCON fallback-history edge cases have not yet been verified
    /// against the adapter implementation.
    pub fn select(&self, values: &HashMap<String, String>) -> Result<Self, Error> {
        let view = Config::new(project_tree(&self.root));
        let dimensional = super::DimensionalConfig::from_config(view)?;
        if !dimensional.dimension_available {
            return Ok(self.clone());
        }
        let index = dimensional
            .dimensions
            .build_index(values)
            .map_err(|e| Error(e.to_string()))?;
        let mut base = self.root.clone();
        base.remove(&["dimensions".to_owned()]);
        let mut overlay = Tree::default();
        for leaf in &dimensional.items {
            let dimension_position = leaf
                .path
                .iter()
                .position(|s| s.contains("dimension:"))
                .expect("discovered dimension");
            base.remove(&leaf.path[..=dimension_position]);
            if leaf.item.matches(&index) {
                let expected = format!("dimension:{}", leaf.item.pattern());
                if let Some(position) = leaf.path.iter().position(|s| s == &expected) {
                    let mut target = leaf.path.clone();
                    target.remove(position);
                    if let Some((value, prior, reset)) = self.root.find(&leaf.path) {
                        overlay.insert(&target, value.clone(), prior.cloned(), reset);
                    }
                }
            }
        }
        Ok(Self {
            root: overlay.with_fallback(base)?,
        })
    }

    /// Resolve through the HOCON adapter and return a core configuration.
    ///
    /// Resolution is not yet implemented by the core; this is a temporary
    /// bridge that reconstructs the parser's resolver tree.
    pub fn resolve(&self) -> Result<Config, Error> {
        let env: HashMap<String, String> = std::env::vars_os()
            .filter_map(|(key, value)| Some((key.into_string().ok()?, value.into_string().ok()?)))
            .collect();
        let options = hocon::resolver::InternalResolveOptions::new(env);
        let value = hocon::resolver::resolve_tree(to_vendor_tree(&self.root)?, &options)
            .map_err(|error| Error(error.to_string()))?;
        match super::convert_value(&value)? {
            Value::Object(object) => Ok(Config::new(object)),
            _ => Err(Error("configuration root must be an object".into())),
        }
    }
}

impl Tree {
    fn merge_include(&mut self, source: Tree, prefix: &[String]) -> Result<(), Error> {
        let Tree {
            fields,
            prior_values,
            reset_keys,
        } = source;
        for (key, incoming) in fields {
            let mut full = prefix.to_vec();
            full.push(key.clone());
            let existing = self
                .fields
                .iter()
                .find(|(name, _)| name == &key)
                .map(|(_, value)| value.clone());
            let old_prior = self
                .prior_values
                .iter()
                .find(|(name, _)| name == &key)
                .map(|(_, value)| value.clone());
            if let (Some(mut old), Some(new)) = (
                existing.as_ref().and_then(object_tree),
                object_tree(&incoming),
            ) {
                if let Some(prior) = folding::fold_or_skip_prior(
                    existing.as_ref().expect("object present"),
                    &full,
                    old_prior.as_ref(),
                )? {
                    put(
                        &mut self.prior_values,
                        key.clone(),
                        folding::fold_nested_self_refs(&prior, &full),
                    );
                }
                old.merge_include(new, &full)?;
                put(&mut self.fields, key, Expression::Object(old));
                continue;
            }
            if let Some(existing) = existing {
                if reset_keys.contains(&key) {
                    self.prior_values.retain(|(name, _)| name != &key);
                } else if let Some(prior) =
                    folding::fold_or_skip_prior(&existing, &full, old_prior.as_ref())?
                {
                    let prior = match prior_values.iter().find(|(name, _)| name == &key) {
                        Some((_, source_prior)) => {
                            folding::fold_known_absent(source_prior, &full, &prior)?
                        }
                        None => prior,
                    };
                    put(&mut self.prior_values, key.clone(), prior);
                }
            }
            put(&mut self.fields, key, incoming);
        }
        for (key, prior) in prior_values {
            if !self.prior_values.iter().any(|(name, _)| name == &key) {
                self.prior_values.push((key, prior));
            }
        }
        self.reset_keys.extend(reset_keys);
        Ok(())
    }

    fn assign_at(
        &mut self,
        path: &[String],
        prefix: &[String],
        value: Expression,
    ) -> Result<(), Error> {
        let (key, tail) = path
            .split_first()
            .ok_or_else(|| Error("assignment path is empty".into()))?;
        let mut full = prefix.to_vec();
        full.push(key.clone());
        if !tail.is_empty() {
            let index = match self.fields.iter().position(|(name, _)| name == key) {
                Some(index) => index,
                None => {
                    self.fields
                        .push((key.clone(), Expression::Object(Tree::default())));
                    self.fields.len() - 1
                }
            };
            if !matches!(self.fields[index].1, Expression::Object(_)) {
                self.fields[index].1 =
                    Expression::Object(object_tree(&self.fields[index].1).unwrap_or_default());
            }
            if let Expression::Object(child) = &mut self.fields[index].1 {
                child.assign_at(tail, &full, value)?;
            }
            return Ok(());
        }
        let existing = self
            .fields
            .iter()
            .find(|(name, _)| name == key)
            .map(|(_, value)| value.clone());
        let previous = self
            .prior_values
            .iter()
            .find(|(name, _)| name == key)
            .map(|(_, value)| value.clone());
        if !folding::contains_self_ref(&value, &full, true) {
            self.reset_keys.insert(key.clone());
        }
        if let Some(existing) = &existing {
            let nested = match (existing, &value) {
                (Expression::Object(old), Expression::Object(new)) => new
                    .fields
                    .iter()
                    .all(|(name, _)| old.fields.iter().any(|(old, _)| old == name)),
                (Expression::Object(_), _) => true,
                _ => false,
            };
            let prior = if nested {
                folding::fold_nested_self_refs(existing, &full)
            } else {
                existing.clone()
            };
            if let Some(prior) = folding::fold_or_skip_prior(&prior, &full, previous.as_ref())? {
                put(&mut self.prior_values, key.clone(), prior);
            }
        }
        if let (Some(mut old), Expression::Object(new)) =
            (existing.as_ref().and_then(object_tree), &value)
        {
            for (child, value) in &new.fields {
                old.assign_at(std::slice::from_ref(child), &full, value.clone())?;
            }
            put(&mut self.fields, key.clone(), Expression::Object(old));
        } else {
            put(&mut self.fields, key.clone(), value);
        }
        Ok(())
    }

    fn remove(&mut self, path: &[String]) {
        if let Some((key, rest)) = path.split_first() {
            if rest.is_empty() {
                self.fields.retain(|(k, _)| k != key);
                self.prior_values.retain(|(k, _)| k != key);
                self.reset_keys.remove(key);
            } else if let Some((_, Expression::Object(child))) =
                self.fields.iter_mut().find(|(k, _)| k == key)
            {
                child.remove(rest);
            }
        }
    }

    fn find(&self, path: &[String]) -> Option<(&Expression, Option<&Expression>, bool)> {
        let (key, rest) = path.split_first()?;
        let value = &self.fields.iter().find(|(k, _)| k == key)?.1;
        if rest.is_empty() {
            Some((
                value,
                self.prior_values
                    .iter()
                    .find(|(k, _)| k == key)
                    .map(|(_, v)| v),
                self.reset_keys.contains(key),
            ))
        } else if let Expression::Object(child) = value {
            child.find(rest)
        } else {
            None
        }
    }

    fn insert(
        &mut self,
        path: &[String],
        value: Expression,
        prior: Option<Expression>,
        reset: bool,
    ) {
        let Some((key, rest)) = path.split_first() else {
            return;
        };
        if rest.is_empty() {
            put(&mut self.fields, key.clone(), value);
            self.prior_values.retain(|(k, _)| k != key);
            if let Some(prior) = prior {
                put(&mut self.prior_values, key.clone(), prior);
            }
            if reset {
                self.reset_keys.insert(key.clone());
            } else {
                self.reset_keys.remove(key);
            }
        } else {
            if !self.fields.iter().any(|(k, _)| k == key) {
                self.fields
                    .push((key.clone(), Expression::Object(Tree::default())));
            }
            let child = &mut self
                .fields
                .iter_mut()
                .find(|(k, _)| k == key)
                .expect("inserted key")
                .1;
            if !matches!(child, Expression::Object(_)) {
                *child = Expression::Object(Tree::default());
            }
            if let Expression::Object(child) = child {
                child.insert(rest, value, prior, reset);
            }
        }
    }

    fn with_fallback(self, mut fallback: Tree) -> Result<Tree, Error> {
        for (key, higher) in self.fields {
            let old_prior = self
                .prior_values
                .iter()
                .find(|(k, _)| k == &key)
                .map(|(_, v)| v.clone());
            if let Some(index) = fallback.fields.iter().position(|(k, _)| k == &key) {
                let barrier = self
                    .prior_values
                    .iter()
                    .find(|(k, _)| k == &key)
                    .is_some_and(|(_, v)| !matches!(v, Expression::Object(_)));
                match (higher, &fallback.fields[index].1) {
                    (Expression::Object(higher), Expression::Object(lower)) if !barrier => {
                        let merged = higher.with_fallback(lower.clone())?;
                        fallback.fields.remove(index);
                        fallback
                            .fields
                            .push((key.clone(), Expression::Object(merged)));
                    }
                    (higher, lower) => {
                        let lower = lower.clone();
                        fallback.fields[index].1 = higher;
                        if !fallback.prior_values.iter().any(|(k, _)| k == &key) {
                            if let Some(prior) = folding::fold_or_skip_prior(
                                &lower,
                                std::slice::from_ref(&key),
                                None,
                            )? {
                                fallback.prior_values.push((key.clone(), prior));
                            }
                        }
                    }
                }
            } else {
                fallback.fields.push((key.clone(), higher));
            }
            if let Some(prior) = old_prior {
                put(&mut fallback.prior_values, key, prior);
            }
        }
        Ok(fallback)
    }
}

fn object_tree(value: &Expression) -> Option<Tree> {
    match value {
        Expression::Object(tree) => Some(tree.clone()),
        Expression::Value(Value::Object(object)) => Some(Tree {
            fields: object
                .iter()
                .map(|(key, value)| (key.to_owned(), Expression::Value(value.clone())))
                .collect(),
            ..Tree::default()
        }),
        _ => None,
    }
}

fn put(entries: &mut Vec<(String, Expression)>, key: String, value: Expression) {
    if let Some((_, current)) = entries.iter_mut().find(|(k, _)| k == &key) {
        *current = value;
    } else {
        entries.push((key, value));
    }
}

fn project_tree(tree: &Tree) -> Object {
    let mut object = Object::new();
    for (key, value) in &tree.fields {
        object.insert(key.clone(), project_expression(value));
    }
    object
}

fn project_expression(value: &Expression) -> Value {
    match value {
        Expression::Value(value) => value.clone(),
        Expression::Object(tree) => Value::Object(project_tree(tree)),
        Expression::Array(values) => Value::Array(values.iter().map(project_expression).collect()),
        _ => Value::String("<deferred>".into()),
    }
}

fn from_vendor_tree(tree: hocon::resolver::ResObj) -> Result<Tree, Error> {
    Ok(Tree {
        fields: tree
            .fields
            .into_iter()
            .map(|(k, v)| Ok((k, from_vendor_expr(v)?)))
            .collect::<Result<_, Error>>()?,
        prior_values: tree
            .prior_values
            .into_iter()
            .map(|(k, v)| Ok((k, from_vendor_expr(v)?)))
            .collect::<Result<_, Error>>()?,
        reset_keys: tree.reset_keys,
    })
}

fn from_vendor_expr(expr: hocon::resolver::ResolverValue) -> Result<Expression, Error> {
    use hocon::resolver::ResolverValue as V;
    Ok(match expr {
        V::Resolved(value) => Expression::Value(super::convert_value(&value)?),
        V::Obj(tree) => Expression::Object(from_vendor_tree(tree)?),
        V::UnresolvedArray(values) => Expression::Array(
            values
                .into_iter()
                .map(from_vendor_expr)
                .collect::<Result<_, _>>()?,
        ),
        V::Concat(concat) => Expression::Concat {
            nodes: concat
                .nodes
                .into_iter()
                .map(from_vendor_expr)
                .collect::<Result<_, _>>()?,
            separators: concat.separator_flags,
            line: concat.line,
            column: concat.col,
        },
        V::Subst(sub) => {
            let known_absent = sub.known_absent();
            Expression::Substitution(Substitution {
                segments: sub
                    .segments
                    .into_iter()
                    .map(|s| Segment {
                        text: s.text,
                        line: s.line,
                        column: s.col,
                    })
                    .collect(),
                optional: sub.optional,
                known_absent,
                list_suffix: sub.list_suffix,
                line: sub.line,
                column: sub.col,
                prefix_len: sub.prefix_len,
            })
        }
    })
}

fn to_vendor_tree(tree: &Tree) -> Result<hocon::resolver::ResObj, Error> {
    Ok(hocon::resolver::ResObj {
        fields: tree
            .fields
            .iter()
            .map(|(k, v)| Ok((k.clone(), to_vendor_expr(v)?)))
            .collect::<Result<_, Error>>()?,
        prior_values: tree
            .prior_values
            .iter()
            .map(|(k, v)| Ok((k.clone(), to_vendor_expr(v)?)))
            .collect::<Result<_, Error>>()?,
        reset_keys: tree.reset_keys.clone(),
    })
}

fn to_vendor_expr(expr: &Expression) -> Result<hocon::resolver::ResolverValue, Error> {
    use hocon::resolver::types::{ConcatPlaceholder, SubstPlaceholder};
    use hocon::resolver::ResolverValue as V;
    Ok(match expr {
        Expression::Value(value) => V::Resolved(to_vendor_value(value)),
        Expression::Object(tree) => V::Obj(to_vendor_tree(tree)?),
        Expression::Array(values) => V::UnresolvedArray(
            values
                .iter()
                .map(to_vendor_expr)
                .collect::<Result<_, _>>()?,
        ),
        Expression::Concat {
            nodes,
            separators,
            line,
            column,
        } => {
            if nodes.len() != separators.len() {
                return Err(Error("concat separator count mismatch".into()));
            }
            V::Concat(ConcatPlaceholder {
                nodes: nodes.iter().map(to_vendor_expr).collect::<Result<_, _>>()?,
                separator_flags: separators.clone(),
                line: *line,
                col: *column,
            })
        }
        Expression::Substitution(sub) => V::Subst(SubstPlaceholder::from_parts(
            sub.segments
                .iter()
                .map(|s| hocon::Segment {
                    text: s.text.clone(),
                    line: s.line,
                    col: s.column,
                })
                .collect(),
            sub.optional,
            sub.known_absent,
            sub.list_suffix,
            sub.line,
            sub.column,
            sub.prefix_len,
        )),
    })
}

fn to_vendor_value(value: &Value) -> hocon::HoconValue {
    use hocon::{HoconValue as V, ScalarValue};
    match value {
        Value::Null => V::Scalar(ScalarValue::null()),
        Value::Bool(value) => V::Scalar(ScalarValue::boolean(*value)),
        Value::Number(value) => V::Scalar(ScalarValue::number(value.clone())),
        Value::String(value) => V::Scalar(ScalarValue::string(value.clone())),
        Value::Array(values) => V::Array(values.iter().map(to_vendor_value).collect()),
        Value::Object(object) => V::Object(
            object
                .iter()
                .map(|(k, v)| (k.to_owned(), to_vendor_value(v)))
                .collect(),
        ),
    }
}
