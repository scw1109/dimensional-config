//! Experimental core-owned substitution resolution.
use super::{Error, Expression, Object, Substitution, Tree, Value};
use crate::core::Config;
use std::collections::{HashMap, HashSet};

pub(super) fn resolve(root: &Tree, env: &HashMap<String, String>) -> Result<Config, Error> {
    let mut resolver = Resolver {
        root,
        env,
        active: HashSet::new(),
        prior_active: HashSet::new(),
        cache: HashMap::new(),
    };
    Ok(Config::new(resolver.object(root, &[])?))
}

struct Resolver<'a> {
    root: &'a Tree,
    env: &'a HashMap<String, String>,
    active: HashSet<Vec<String>>,
    prior_active: HashSet<Vec<String>>,
    cache: HashMap<Vec<String>, Value>,
}

impl Resolver<'_> {
    fn object(&mut self, tree: &Tree, path: &[String]) -> Result<Object, Error> {
        let mut result = Object::new();
        for (key, expression) in &tree.fields {
            let mut field = path.to_vec();
            field.push(key.clone());
            if !self
                .prior_active
                .iter()
                .any(|prior| path.starts_with(prior))
            {
                self.cache.remove(&field);
            }
            self.active.insert(field.clone());
            let mut resolved = self.expression(expression, &field);
            if matches!(resolved, Ok(None) | Ok(Some(Value::Object(_)))) {
                if let Some((_, prior)) = tree.prior_values.iter().find(|(name, _)| name == key) {
                    self.prior_active.insert(field.clone());
                    let previous = self.expression(prior, &field);
                    self.prior_active.remove(&field);
                    resolved = match (resolved?, previous?) {
                        (None, previous) => Ok(previous),
                        (Some(Value::Object(current)), Some(Value::Object(previous))) => {
                            Ok(Some(Value::Object(merge_objects(previous, &current))))
                        }
                        (current, _) => Ok(current),
                    };
                }
            }
            self.active.remove(&field);
            if let Some(value) = resolved? {
                self.cache_value(&field, &value);
                result.insert(key.clone(), value);
            }
        }
        Ok(result)
    }

    fn cache_value(&mut self, path: &[String], value: &Value) {
        self.cache.insert(path.to_vec(), value.clone());
        if let Value::Object(object) = value {
            for (key, child) in object.iter() {
                let mut path = path.to_vec();
                path.push(key.to_owned());
                self.cache_value(&path, child);
            }
        }
    }

    fn expression(&mut self, expr: &Expression, field: &[String]) -> Result<Option<Value>, Error> {
        match expr {
            Expression::Value(value) => Ok(Some(value.clone())),
            Expression::Object(tree) => Ok(Some(Value::Object(self.object(tree, field)?))),
            Expression::Array(values) => {
                let mut array = Vec::new();
                for value in values {
                    if let Some(value) = self.expression(value, field)? {
                        array.push(value);
                    }
                }
                Ok(Some(Value::Array(array)))
            }
            Expression::Substitution(sub) => self.substitution(sub, field),
            Expression::Concat {
                nodes, separators, ..
            } => {
                if nodes.len() != separators.len() {
                    return Err(Error("concat separator count mismatch".into()));
                }
                let mut values = Vec::new();
                for (node, separator) in nodes.iter().zip(separators) {
                    if let Some(value) = self.expression(node, field)? {
                        values.push((value, *separator));
                    }
                }
                concatenate(values)
            }
        }
    }

    fn substitution(
        &mut self,
        sub: &Substitution,
        field: &[String],
    ) -> Result<Option<Value>, Error> {
        if sub.known_absent {
            return if sub.optional {
                Ok(None)
            } else {
                Err(Error("required folded substitution is absent".into()))
            };
        }
        let target: Vec<String> = sub
            .segments
            .iter()
            .map(|segment| segment.text.clone())
            .collect();
        if target.is_empty() {
            return Err(Error("empty substitution path".into()));
        }
        if let Some(value) = self.cache.get(&target) {
            return Ok(Some(value.clone()));
        }
        if target.len() > field.len()
            && target.starts_with(field)
            && self.active.contains(field)
            && !self.prior_active.contains(field)
        {
            if let Some((_, Some(prior), _)) = self.root.find(field) {
                let prior = prior.clone();
                self.prior_active.insert(field.to_vec());
                let resolved = self.expression(&prior, field);
                self.prior_active.remove(field);
                let mut value = resolved?;
                for segment in &target[field.len()..] {
                    value = match value {
                        Some(Value::Object(object)) => object.get(segment).cloned(),
                        _ => None,
                    };
                }
                if value.is_some() || sub.optional {
                    return Ok(value);
                }
                return Err(Error(format!("unresolved prior substitution: {target:?}")));
            }
        }
        if self.active.contains(&target) {
            if field.starts_with(&target) && !self.prior_active.contains(&target) {
                if let Some((_, Some(prior), _)) = self.root.find(&target) {
                    let prior = prior.clone();
                    if !super::folding::contains_self_ref(&prior, &target, false) {
                        self.prior_active.insert(target.clone());
                        let value = self.expression(&prior, field);
                        self.prior_active.remove(&target);
                        return value;
                    }
                }
            }
            return if sub.optional {
                Ok(None)
            } else {
                Err(Error(format!(
                    "cyclic or missing prior substitution: {target:?}"
                )))
            };
        }
        if let Some((value, prior, _)) = self.root.find(&target) {
            let value = value.clone();
            let prior = prior.cloned();
            self.active.insert(target.clone());
            let mut resolved = self.expression(&value, &target);
            if target.len() == 1 && matches!(resolved, Ok(Some(Value::Object(_)))) {
                if let Some(prior) = prior {
                    self.prior_active.insert(target.clone());
                    let previous = self.expression(&prior, &target);
                    self.prior_active.remove(&target);
                    resolved = match (resolved?, previous?) {
                        (Some(Value::Object(current)), Some(Value::Object(previous))) => {
                            Ok(Some(Value::Object(merge_objects(previous, &current))))
                        }
                        (current, _) => Ok(current),
                    };
                }
            }
            self.active.remove(&target);
            return resolved;
        }
        // A path can descend through an object-valued expression currently
        // under evaluation, rather than a syntactic Object node. Look through
        // that field's previous assignment when the path is not yet visible.
        for prefix_len in (1..target.len()).rev() {
            let prefix = target[..prefix_len].to_vec();
            if !self.active.contains(&prefix) || self.prior_active.contains(&prefix) {
                continue;
            }
            if let Some((current, prior, _)) = self.root.find(&prefix) {
                if let Some(expression) = lookup_expression(current, &target[prefix_len..]) {
                    self.active.insert(target.clone());
                    let value = self.expression(&expression, &target);
                    self.active.remove(&target);
                    return value;
                }
                let Some(prior) = prior else { continue };
                let prior = prior.clone();
                self.prior_active.insert(prefix.clone());
                let value = self.expression(&prior, &prefix);
                self.prior_active.remove(&prefix);
                let mut value = value?;
                for segment in &target[prefix_len..] {
                    value = match value {
                        Some(Value::Object(object)) => object.get(segment).cloned(),
                        _ => None,
                    };
                }
                if value.is_some() {
                    return Ok(value);
                }
            }
        }
        if sub.prefix_len > 0 && sub.prefix_len < target.len() {
            let original = &target[sub.prefix_len..];
            if self.root.find(original).is_some() || self.cache.contains_key(original) {
                let mut fallback = sub.clone();
                fallback.segments = fallback.segments[sub.prefix_len..].to_vec();
                fallback.prefix_len = 0;
                return self.substitution(&fallback, field);
            }
        }
        let name = target.join(".");
        let mut candidates = vec![name.clone()];
        if sub.prefix_len > 0 && sub.prefix_len < target.len() {
            candidates.push(target[sub.prefix_len..].join("."));
        }
        for candidate in candidates {
            if sub.list_suffix {
                let mut values = Vec::new();
                while let Some(value) = self.env.get(&format!("{candidate}_{}", values.len())) {
                    values.push(Value::String(value.clone()));
                }
                if !values.is_empty() {
                    return Ok(Some(Value::Array(values)));
                }
            } else if let Some(value) = self.env.get(&candidate) {
                return Ok(Some(Value::String(value.clone())));
            }
        }
        if sub.optional {
            Ok(None)
        } else {
            Err(Error(format!("unresolved substitution: {name}")))
        }
    }
}

fn lookup_expression(expression: &Expression, path: &[String]) -> Option<Expression> {
    if path.is_empty() {
        return Some(expression.clone());
    }
    match expression {
        Expression::Object(tree) => {
            let value = &tree.fields.iter().find(|(key, _)| key == &path[0])?.1;
            lookup_expression(value, &path[1..])
        }
        Expression::Value(Value::Object(object)) => {
            let value = object.get(&path[0])?.clone();
            lookup_expression(&Expression::Value(value), &path[1..])
        }
        Expression::Concat { nodes, .. } => nodes.iter().rev().find_map(|node| match node {
            Expression::Object(_) | Expression::Value(Value::Object(_)) => {
                lookup_expression(node, path)
            }
            _ => None,
        }),
        _ => None,
    }
}

fn concatenate(values: Vec<(Value, bool)>) -> Result<Option<Value>, Error> {
    if values.is_empty() {
        return Ok(None);
    }
    if values.len() == 1 {
        return Ok(values.into_iter().next().map(|(value, _)| value));
    }
    let structured = values
        .iter()
        .any(|(value, _)| matches!(value, Value::Object(_) | Value::Array(_)));
    if !structured {
        let mut text = String::new();
        for (value, _) in values {
            match value {
                Value::Null => text.push_str("null"),
                Value::Bool(value) => text.push_str(if value { "true" } else { "false" }),
                Value::Number(value) | Value::String(value) => text.push_str(&value),
                _ => unreachable!(),
            }
        }
        return Ok(Some(Value::String(text)));
    }
    let mut values = values
        .into_iter()
        .filter_map(|(value, sep)| (!sep).then_some(value));
    let Some(mut result) = values.next() else {
        return Ok(None);
    };
    for next in values {
        result = match (result, next) {
            (Value::Array(mut left), Value::Array(right)) => {
                left.extend(right);
                Value::Array(left)
            }
            (Value::Array(mut left), Value::Object(right)) => {
                left.extend(
                    numeric_object(&right)
                        .ok_or_else(|| Error("incompatible concatenation types".into()))?,
                );
                Value::Array(left)
            }
            (Value::Object(left), Value::Array(right)) => {
                let mut left = numeric_object(&left)
                    .ok_or_else(|| Error("incompatible concatenation types".into()))?;
                left.extend(right);
                Value::Array(left)
            }
            (Value::Object(left), Value::Object(right)) => {
                Value::Object(merge_objects(left, &right))
            }
            _ => return Err(Error("incompatible concatenation types".into())),
        };
    }
    Ok(Some(result))
}

fn merge_objects(mut left: Object, right: &Object) -> Object {
    for (key, value) in right.iter() {
        let merged = match (left.get(key), value) {
            (Some(Value::Object(old)), Value::Object(new)) => {
                Value::Object(merge_objects(old.clone(), new))
            }
            _ => value.clone(),
        };
        left.insert(key.to_owned(), merged);
    }
    left
}

fn numeric_object(object: &Object) -> Option<Vec<Value>> {
    let mut values = object
        .iter()
        .filter_map(|(key, value)| {
            if key.is_empty()
                || (key.len() > 1 && key.starts_with('0'))
                || !key.bytes().all(|b| b.is_ascii_digit())
            {
                return None;
            }
            Some((key.parse::<i32>().ok()?, value.clone()))
        })
        .collect::<Vec<_>>();
    if values.is_empty() {
        return None;
    }
    values.sort_by_key(|(index, _)| *index);
    Some(values.into_iter().map(|(_, value)| value).collect())
}
