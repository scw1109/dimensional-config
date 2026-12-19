//! Format-independent, insertion-ordered configuration values.
//!
//! Paths accepted by this module are slices of literal segments. In particular,
//! a dot inside a segment is not interpreted as a path separator.

use std::fmt;
use std::path::Path;

/// Experimental lossless deferred-tree representation.
pub mod deferred;

/// A value in the format-independent configuration tree.
///
/// Number text is retained exactly, so large integers do not lose precision.
#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    /// Explicit null.
    Null,
    /// Boolean.
    Bool(bool),
    /// Number in its original textual representation.
    Number(String),
    /// String.
    String(String),
    /// Ordered array.
    Array(Vec<Value>),
    /// Ordered object; keys occur at most once.
    Object(Object),
}

impl Value {
    /// Return the contained string, without scalar coercion.
    pub fn as_str(&self) -> Option<&str> {
        match self {
            Self::String(value) => Some(value),
            _ => None,
        }
    }

    /// Return whether this is null.
    pub fn is_null(&self) -> bool {
        matches!(self, Self::Null)
    }

    /// Return the contained object.
    pub fn as_object(&self) -> Option<&Object> {
        match self {
            Self::Object(object) => Some(object),
            _ => None,
        }
    }
}

/// An insertion-ordered mapping of literal keys to values.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Object(Vec<(String, Value)>);

impl std::ops::Index<&str> for Object {
    type Output = Value;

    fn index(&self, key: &str) -> &Self::Output {
        self.get(key).expect("object key not found")
    }
}

impl Object {
    /// Create an empty object.
    pub fn new() -> Self {
        Self::default()
    }

    /// Return a value by literal key.
    pub fn get(&self, key: &str) -> Option<&Value> {
        self.0.iter().find(|(k, _)| k == key).map(|(_, v)| v)
    }

    /// Insert or replace a key without changing its position when replacing.
    pub fn insert(&mut self, key: String, value: Value) -> Option<Value> {
        if let Some((_, old)) = self.0.iter_mut().find(|(k, _)| k == &key) {
            Some(std::mem::replace(old, value))
        } else {
            self.0.push((key, value));
            None
        }
    }

    /// Iterate in insertion order.
    pub fn iter(&self) -> impl Iterator<Item = (&str, &Value)> {
        self.0.iter().map(|(k, v)| (k.as_str(), v))
    }

    fn remove(&mut self, key: &str) {
        if let Some(index) = self.0.iter().position(|(k, _)| k == key) {
            self.0.remove(index);
        }
    }

    fn insert_path(&mut self, path: &[String], value: Value) {
        let Some((first, rest)) = path.split_first() else {
            return;
        };
        if rest.is_empty() {
            self.insert(first.clone(), value);
            return;
        }
        let index = match self.0.iter().position(|(key, _)| key == first) {
            Some(index) => index,
            None => {
                self.insert(first.clone(), Value::Object(Object::new()));
                self.0.len() - 1
            }
        };
        if !matches!(self.0[index].1, Value::Object(_)) {
            self.0[index].1 = Value::Object(Object::new());
        }
        if let Value::Object(child) = &mut self.0[index].1 {
            child.insert_path(rest, value);
        }
    }

    /// Merge a lower-priority object, recursively filling missing fields.
    pub fn with_fallback(&self, fallback: &Object) -> Object {
        let mut result = self.clone();
        for (key, lower) in fallback.iter() {
            match result.0.iter_mut().find(|(k, _)| k == key) {
                Some((_, Value::Object(higher))) => {
                    if let Value::Object(lower) = lower {
                        *higher = higher.with_fallback(lower);
                    }
                }
                Some(_) => {}
                None => {
                    result.insert(key.to_owned(), lower.clone());
                }
            }
        }
        result
    }
}

/// A resolved dimensional configuration operating entirely on the core tree.
///
/// This incremental API does not yet support deferred substitution resolution.
#[derive(Clone, Debug)]
pub struct DimensionalConfig {
    /// The original configuration.
    pub original: Config,
    /// Base configuration with dimension definitions and discovered blocks removed.
    pub base: Config,
    /// Declared dimensions.
    pub dimensions: crate::DefinedDimensions,
    /// Whether a non-null dimensions definition exists.
    pub dimension_available: bool,
    /// Discovered non-null leaves in ascending rank order.
    pub items: Vec<DimensionLeaf>,
}

/// A leaf governed by a dimension pattern.
#[derive(Clone, Debug, PartialEq)]
pub struct DimensionLeaf {
    /// Dimension pattern and precedence.
    pub item: crate::DimensionItem,
    /// Literal path of the leaf in the original tree.
    pub path: Vec<String>,
    /// Value of the leaf.
    pub value: Value,
}

impl DimensionalConfig {
    /// Split a resolved core tree into its base and dimension leaves.
    pub fn from_config(original: Config) -> Result<Self, Error> {
        let definition = match original.root.get("dimensions") {
            None | Some(Value::Null) => {
                return Ok(Self {
                    base: original.clone(),
                    original,
                    dimensions: Default::default(),
                    dimension_available: false,
                    items: Vec::new(),
                });
            }
            Some(Value::Object(object)) => object,
            _ => return Err(Error("dimensions must be an object".into())),
        };
        let mut dimensions = crate::DefinedDimensions::default();
        if let Some(keys) = definition.get("dimension-keys") {
            dimensions.dimension_keys = string_list(keys)?;
        }
        if let Some(available) = definition.get("available-dimensions") {
            let Value::Object(available) = available else {
                return Err(Error("available-dimensions must be an object".into()));
            };
            for (key, value) in available.iter() {
                if matches!(value, Value::Array(_)) {
                    dimensions
                        .available_dimensions
                        .insert(key.into(), string_list(value)?);
                }
            }
        }
        let mut root = original.root.clone();
        root.remove("dimensions");
        let mut items = Vec::new();
        strip(&mut root, &mut Vec::new(), &dimensions, &mut items)?;
        items.sort_by_key(|leaf| leaf.item.rank());
        Ok(Self {
            original,
            base: Config::new(root),
            dimensions,
            dimension_available: true,
            items,
        })
    }

    /// Create an independent selector.
    pub fn selector(&self) -> Selector<'_> {
        Selector {
            config: self,
            values: Default::default(),
        }
    }
}

fn string_list(value: &Value) -> Result<Vec<String>, Error> {
    let Value::Array(values) = value else {
        return Err(Error("expected list".into()));
    };
    values
        .iter()
        .map(|value| match value {
            Value::String(s) | Value::Number(s) => Ok(s.clone()),
            Value::Bool(b) => Ok(b.to_string()),
            _ => Err(Error("expected scalar list".into())),
        })
        .collect()
}

fn strip(
    object: &mut Object,
    path: &mut Vec<String>,
    dimensions: &crate::DefinedDimensions,
    items: &mut Vec<DimensionLeaf>,
) -> Result<(), Error> {
    let keys = object
        .0
        .iter()
        .map(|(key, _)| key.clone())
        .collect::<Vec<_>>();
    for key in keys {
        path.push(key.clone());
        let index = object
            .0
            .iter()
            .position(|(k, _)| k == &key)
            .expect("existing key");
        if key.contains("dimension:") {
            let before = items.len();
            collect_leaves(&object.0[index].1, path, dimensions, items)?;
            if items.len() > before {
                object.remove(&key);
            }
        } else if let Value::Object(child) = &mut object.0[index].1 {
            strip(child, path, dimensions, items)?;
        }
        path.pop();
    }
    Ok(())
}

fn collect_leaves(
    value: &Value,
    path: &mut Vec<String>,
    dimensions: &crate::DefinedDimensions,
    items: &mut Vec<DimensionLeaf>,
) -> Result<(), Error> {
    if let Value::Object(object) = value {
        for (key, child) in object.iter() {
            path.push(key.to_owned());
            collect_leaves(child, path, dimensions, items)?;
            path.pop();
        }
    } else if !matches!(value, Value::Null) {
        let segment = path
            .iter()
            .find(|s| s.contains("dimension:"))
            .expect("dimension ancestor");
        if segment.contains('"') {
            return Err(Error("dimension path contains an escaped quote".into()));
        }
        let item = crate::DimensionItem::parse(&format!("{segment}\""), dimensions)
            .map_err(|e| Error(e.to_string()))?;
        items.push(DimensionLeaf {
            item,
            path: path.clone(),
            value: value.clone(),
        });
    }
    Ok(())
}

/// Selection values for a resolved core configuration.
pub struct Selector<'a> {
    config: &'a DimensionalConfig,
    values: std::collections::HashMap<String, String>,
}

impl Selector<'_> {
    /// Set or replace a dimension value.
    pub fn set(&mut self, key: impl Into<String>, value: impl Into<String>) -> &mut Self {
        self.values.insert(key.into(), value.into());
        self
    }

    /// Select matching leaves, overlaying them over the base tree.
    pub fn get_config(&self) -> Result<Config, Error> {
        if !self.config.dimension_available {
            return Ok(self.config.original.clone());
        }
        let index = self
            .config
            .dimensions
            .build_index(&self.values)
            .map_err(|e| Error(e.to_string()))?;
        let mut overlay = Object::new();
        for leaf in &self.config.items {
            if leaf.item.matches(&index) {
                let mut path = leaf.path.clone();
                let expected = format!("dimension:{}", leaf.item.pattern());
                if let Some(position) = path.iter().position(|segment| segment == &expected) {
                    path.remove(position);
                    overlay.insert_path(&path, leaf.value.clone());
                }
            }
        }
        Ok(Config::new(overlay).with_fallback(&self.config.base))
    }
}

/// Failure to parse a format or access a value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Error(pub String);

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for Error {}

/// A root configuration object.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Config {
    root: Object,
}

impl Config {
    /// Construct a configuration from an ordered root object.
    pub fn new(root: Object) -> Self {
        Self { root }
    }

    /// Return the root object.
    pub fn root(&self) -> &Object {
        &self.root
    }

    /// Look up a path of literal segments.
    pub fn get(&self, path: &[&str]) -> Option<&Value> {
        let (first, rest) = path.split_first()?;
        let mut value = self.root.get(first)?;
        for key in rest {
            value = match value {
                Value::Object(object) => object.get(key)?,
                _ => return None,
            };
        }
        Some(value)
    }

    fn scalar(&self, path: &[&str]) -> Result<String, Error> {
        match self.get(path) {
            Some(Value::String(s) | Value::Number(s)) => Ok(s.clone()),
            Some(Value::Bool(b)) => Ok(b.to_string()),
            _ => Err(Error(format!("missing or non-scalar path: {path:?}"))),
        }
    }

    /// Return a scalar converted to text.
    pub fn get_string(&self, path: &[&str]) -> Result<String, Error> {
        self.scalar(path)
    }

    /// Return a signed integer.
    pub fn get_i64(&self, path: &[&str]) -> Result<i64, Error> {
        let text = self.scalar(path)?;
        text.parse()
            .ok()
            .or_else(|| whole_decimal_to_i64(&text))
            .ok_or_else(|| Error(format!("not an integer: {path:?}")))
    }

    /// Return a floating-point number.
    pub fn get_f64(&self, path: &[&str]) -> Result<f64, Error> {
        self.scalar(path)?
            .parse()
            .map_err(|_| Error(format!("not a number: {path:?}")))
    }

    /// Return a boolean.
    pub fn get_bool(&self, path: &[&str]) -> Result<bool, Error> {
        match self.scalar(path)?.to_ascii_lowercase().as_str() {
            "true" | "yes" | "on" => Ok(true),
            "false" | "no" | "off" => Ok(false),
            _ => Err(Error(format!("not a boolean: {path:?}"))),
        }
    }

    /// Return a configuration rooted at an object path.
    pub fn get_config(&self, path: &[&str]) -> Result<Config, Error> {
        match self.get(path) {
            Some(Value::Object(object)) => Ok(Config::new(object.clone())),
            _ => Err(Error(format!("missing or non-object path: {path:?}"))),
        }
    }

    /// Merge a lower-priority configuration.
    pub fn with_fallback(&self, fallback: &Config) -> Config {
        Config::new(self.root.with_fallback(&fallback.root))
    }
}

// Decimal conversion without f64 rounding; handles exponent notation and the
// entire i64 range, and never allocates in proportion to an untrusted exponent.
fn whole_decimal_to_i64(raw: &str) -> Option<i64> {
    if !raw.contains(['.', 'e', 'E']) {
        return None;
    }
    let raw = raw.trim();
    let (negative, body) = match raw.strip_prefix('-') {
        Some(body) => (true, body),
        None => (false, raw.strip_prefix('+').unwrap_or(raw)),
    };
    let (mantissa, exponent) = match body.split_once(['e', 'E']) {
        Some((m, e)) => (m, e.parse::<i32>().ok()?),
        None => (body, 0),
    };
    let (integer, fraction) = mantissa.split_once('.').unwrap_or((mantissa, ""));
    if (integer.is_empty() && fraction.is_empty())
        || !integer.bytes().all(|b| b.is_ascii_digit())
        || !fraction.bytes().all(|b| b.is_ascii_digit())
    {
        return None;
    }
    let combined = format!("{integer}{fraction}");
    let digits = combined.trim_start_matches('0');
    if digits.is_empty() {
        return Some(0);
    }
    let scale = fraction.len() as i64 - i64::from(exponent);
    let magnitude = if scale <= 0 {
        let zeros = (-scale) as usize;
        if digits.len().saturating_add(zeros) > 19 {
            return None;
        }
        format!("{digits}{}", "0".repeat(zeros))
    } else {
        let scale = scale as usize;
        if scale >= digits.len() {
            return None;
        }
        let (whole, fractional) = digits.split_at(digits.len() - scale);
        if !fractional.bytes().all(|b| b == b'0') {
            return None;
        }
        whole.to_owned()
    };
    let magnitude = magnitude.parse::<u64>().ok()?;
    if negative {
        if magnitude == (i64::MAX as u64) + 1 {
            Some(i64::MIN)
        } else {
            i64::try_from(magnitude).ok().map(|n| -n)
        }
    } else {
        i64::try_from(magnitude).ok()
    }
}

/// A format parser producing a core value tree.
pub trait FormatAdapter {
    /// Parse a string into a configuration.
    fn parse(&self, input: &str) -> Result<Config, Error>;
    /// Parse a file into a configuration.
    fn parse_file(&self, path: &Path) -> Result<Config, Error>;
}

/// HOCON parser adapter. Substitutions are resolved while parsing.
#[cfg(feature = "hocon")]
#[derive(Clone, Copy, Debug, Default)]
pub struct HoconAdapter;

#[cfg(feature = "hocon")]
impl FormatAdapter for HoconAdapter {
    fn parse(&self, input: &str) -> Result<Config, Error> {
        convert_config(hocon::parse(input).map_err(|e| Error(format!("HOCON: {e}")))?)
    }

    fn parse_file(&self, path: &Path) -> Result<Config, Error> {
        hocon::parse_file(path)
            .map_err(|e| Error(e.to_string()))
            .and_then(convert_config)
            .map_err(|e| Error(format!("HOCON file {}: {e}", path.display())))
    }
}

#[cfg(feature = "hocon")]
fn convert_config(config: hocon::Config) -> Result<Config, Error> {
    let mut root = Object::new();
    for key in config.keys() {
        let path = format!("\"{}\"", key.replace('\\', "\\\\").replace('"', "\\\""));
        let value = config
            .get(&path)
            .ok_or_else(|| Error(format!("missing key: {key}")))?;
        root.insert(key.to_owned(), convert_value(value)?);
    }
    Ok(Config::new(root))
}

#[cfg(any(feature = "json", feature = "toml", feature = "yaml"))]
mod formats;
#[cfg(feature = "json")]
pub use formats::JsonAdapter;
#[cfg(feature = "toml")]
pub use formats::TomlAdapter;
#[cfg(feature = "yaml")]
pub use formats::YamlAdapter;

pub(super) fn convert_value(value: &hocon::HoconValue) -> Result<Value, Error> {
    use hocon::{HoconValue, ScalarType};
    Ok(match value {
        HoconValue::Object(map) => {
            let mut object = Object::new();
            for (key, value) in map {
                object.insert(key.clone(), convert_value(value)?);
            }
            Value::Object(object)
        }
        HoconValue::Array(values) => {
            Value::Array(values.iter().map(convert_value).collect::<Result<_, _>>()?)
        }
        HoconValue::Scalar(scalar) => match scalar.value_type {
            ScalarType::Null => Value::Null,
            ScalarType::String => Value::String(scalar.raw.clone()),
            ScalarType::Number => Value::Number(scalar.raw.clone()),
            ScalarType::Boolean => Value::Bool(
                scalar
                    .raw
                    .parse()
                    .map_err(|_| Error("invalid boolean".into()))?,
            ),
            _ => return Err(Error("unsupported scalar type".into())),
        },
        _ => return Err(Error("unresolved or unsupported value".into())),
    })
}
