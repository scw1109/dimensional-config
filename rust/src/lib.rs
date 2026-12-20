//! Dimension-aware HOCON configuration selection.
//!
//! A selector overlays matching dimension blocks on the base configuration.
//! Use the unresolved constructors when substitutions should resolve *after*
//! selection; eager constructors resolve them while loading.
//!
//! ```
//! use dimensional_config::DimensionalConfig;
//!
//! let config = DimensionalConfig::from_string(r#"
//!     dimensions {
//!         dimension-keys = [env]
//!         available-dimensions { env = [dev, prod] }
//!     }
//!     greeting = hello
//!     "dimension:env=prod" { greeting = welcome }
//! "#)?;
//! let selected = config.selector().set("env", "prod").get_config()?;
//! assert_eq!(selected.get_string("greeting")?, "welcome");
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
//!
//! See the repository's `rust/README.md` and `rust/SPEC.md` for compatibility
//! notes and limitations.

use std::collections::HashMap;
use std::error::Error;
use std::fmt;
use std::path::Path;

/// Format-independent ordered values and accessors.
pub mod core;

/// HOCON parser maintained as part of this crate, based on hocon-parser.
pub mod hocon;

/// Errors returned while loading a dimensional configuration.
#[derive(Debug)]
pub enum LoadError {
    /// HOCON parsing or resolution failed.
    Hocon(String),
    /// A configuration operation failed.
    Config(String),
    /// A dimension pattern or index is invalid.
    Dimension(DimensionError),
    /// The dimensions definition or path is invalid.
    InvalidDimensions(String),
}

impl fmt::Display for LoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Hocon(e) => e.fmt(f),
            Self::Config(e) => e.fmt(f),
            Self::Dimension(e) => e.fmt(f),
            Self::InvalidDimensions(e) => write!(f, "invalid dimensions: {e}"),
        }
    }
}
impl Error for LoadError {}
impl From<DimensionError> for LoadError {
    fn from(e: DimensionError) -> Self {
        Self::Dimension(e)
    }
}

/// Configuration backed by the owned deferred value tree.
#[derive(Clone, Debug, PartialEq)]
pub struct Config {
    inner: core::deferred::DeferredConfig,
}

impl Config {
    /// Parse HOCON without resolving substitutions.
    pub fn from_string_unresolved(input: &str) -> Result<Self, LoadError> {
        Ok(Self {
            inner: core::deferred::DeferredConfig::parse_owned(input)
                .map_err(|e| LoadError::Hocon(e.to_string()))?,
        })
    }

    /// Return whether substitutions have been resolved.
    pub fn is_resolved(&self) -> bool {
        self.inner.is_resolved()
    }

    /// Return root keys in parser order.
    pub fn keys(&self) -> Vec<&str> {
        self.inner
            .root
            .fields
            .iter()
            .map(|(key, _)| key.as_str())
            .collect()
    }

    /// Return whether a path exists.
    pub fn has(&self, path: &str) -> bool {
        self.inner.contains_path(&path_segments(path))
    }

    /// Return an owned core value, or `None` if missing or unresolved.
    pub fn get(&self, path: &str) -> Option<core::Value> {
        self.inner.get_owned(&path_segments(path))
    }

    /// Get a string, coercing scalar values as HOCON does.
    pub fn get_string(&self, path: &str) -> Result<String, LoadError> {
        let (config, keys) = self.access(path)?;
        config
            .get_string(&keys.iter().map(String::as_str).collect::<Vec<_>>())
            .map_err(|e| LoadError::Config(e.to_string()))
    }

    /// Get an integer.
    pub fn get_i64(&self, path: &str) -> Result<i64, LoadError> {
        let (config, keys) = self.access(path)?;
        config
            .get_i64(&keys.iter().map(String::as_str).collect::<Vec<_>>())
            .map_err(|e| LoadError::Config(e.to_string()))
    }

    /// Get a floating-point number.
    pub fn get_f64(&self, path: &str) -> Result<f64, LoadError> {
        let (config, keys) = self.access(path)?;
        config
            .get_f64(&keys.iter().map(String::as_str).collect::<Vec<_>>())
            .map_err(|e| LoadError::Config(e.to_string()))
    }

    /// Get a boolean.
    pub fn get_bool(&self, path: &str) -> Result<bool, LoadError> {
        let (config, keys) = self.access(path)?;
        config
            .get_bool(&keys.iter().map(String::as_str).collect::<Vec<_>>())
            .map_err(|e| LoadError::Config(e.to_string()))
    }

    /// Return an object as a configuration.
    pub fn get_config(&self, path: &str) -> Result<Self, LoadError> {
        Ok(Self {
            inner: self
                .inner
                .subtree(&path_segments(path))
                .ok_or_else(|| LoadError::Config(format!("missing or non-object path: {path}")))?,
        })
    }

    /// Return an owned list.
    pub fn get_list(&self, path: &str) -> Result<Vec<core::Value>, LoadError> {
        match self.get(path) {
            Some(core::Value::Array(values)) => Ok(values),
            Some(core::Value::Object(object)) => {
                let mut values: Vec<_> = object
                    .iter()
                    .filter_map(|(key, value)| {
                        if key.is_empty()
                            || (key.len() > 1 && key.starts_with('0'))
                            || !key.bytes().all(|byte| byte.is_ascii_digit())
                        {
                            return None;
                        }
                        Some((key.parse::<i32>().ok()?, value.clone()))
                    })
                    .collect();
                if values.is_empty() {
                    return Err(LoadError::Config(format!(
                        "missing or non-list path: {path}"
                    )));
                }
                values.sort_by_key(|(key, _)| *key);
                Ok(values.into_iter().map(|(_, value)| value).collect())
            }
            _ => Err(LoadError::Config(format!(
                "missing or non-list path: {path}"
            ))),
        }
    }

    /// Resolve substitutions against this configuration.
    pub fn resolve(&self) -> Result<Self, LoadError> {
        Ok(Self {
            inner: core::deferred::DeferredConfig::from_resolved(
                &self
                    .inner
                    .resolve_core()
                    .map_err(|e| LoadError::Config(e.to_string()))?,
            ),
        })
    }

    /// Copy one literal segment path to another while retaining deferred history.
    pub fn copy_segments_to(
        &self,
        source: &[String],
        target: &Self,
        destination: &[String],
    ) -> Result<Self, LoadError> {
        Ok(Self {
            inner: self
                .inner
                .copy_to(source, &target.inner, destination)
                .map_err(|e| LoadError::Config(e.to_string()))?,
        })
    }

    fn access(&self, path: &str) -> Result<(core::Config, Vec<String>), LoadError> {
        let keys = path_segments(path);
        let value = self
            .inner
            .get_owned(&keys)
            .ok_or_else(|| LoadError::Config(format!("missing or unresolved path: {path}")))?;
        let mut root = core::Object::new();
        root.insert("value".into(), value);
        Ok((core::Config::new(root), vec!["value".into()]))
    }
}

fn path_segments(path: &str) -> Vec<String> {
    let mut parts = Vec::new();
    let chars: Vec<_> = path.chars().collect();
    let mut index = 0;
    while index < chars.len() {
        let mut part = String::new();
        if chars[index] == '"' {
            index += 1;
            let mut closed = false;
            while index < chars.len() {
                if chars[index] == '\\' && index + 1 < chars.len() {
                    part.push(chars[index + 1]);
                    index += 2;
                } else if chars[index] == '"' {
                    closed = true;
                    index += 1;
                    break;
                } else {
                    part.push(chars[index]);
                    index += 1;
                }
            }
            if !closed {
                return vec![path.to_owned()];
            }
        } else {
            while index < chars.len() && chars[index] != '.' && chars[index] != '"' {
                part.push(chars[index]);
                index += 1;
            }
        }
        parts.push(part);
        if index < chars.len() && chars[index] == '.' {
            index += 1;
        }
    }
    if path.ends_with('.') {
        parts.push(String::new());
    }
    parts
}

/// One discovered leaf and the dimension pattern governing it.
#[derive(Clone, Debug, PartialEq)]
pub struct DimensionLeaf {
    /// Parsed pattern and rank for this leaf.
    pub item: DimensionItem,
    /// Literal path segments including the dimension segment.
    pub path: Vec<String>,
    /// Owned value view; unresolved values are `None`.
    pub value: Option<core::Value>,
}

/// Parsed and separated configuration, retaining the input's resolution state.
#[derive(Clone, Debug)]
pub struct DimensionalConfig {
    /// Original input configuration.
    pub original: Config,
    /// Configuration with the definition and discovered dimension blocks removed.
    pub base: Config,
    /// Parsed dimension definitions.
    pub dimensions: DefinedDimensions,
    /// Whether a non-null `dimensions` definition was present.
    pub dimension_available: bool,
    /// Discovered non-null leaves, sorted by ascending rank.
    pub items: Vec<DimensionLeaf>,
}

impl DimensionalConfig {
    /// Create an independent selector with no dimension values set.
    pub fn selector(&self) -> DimensionalConfigSelector<'_> {
        DimensionalConfigSelector {
            config: self,
            values: HashMap::new(),
        }
    }
    /// Parse a HOCON string, resolving substitutions before selection.
    pub fn from_string(input: &str) -> Result<Self, LoadError> {
        Self::from_config(Config::from_string_unresolved(input)?.resolve()?)
    }

    /// Parse a HOCON file with relative includes, resolving before selection.
    pub fn from_file(path: impl AsRef<Path>) -> Result<Self, LoadError> {
        Self::from_config(
            Config {
                inner: core::deferred::DeferredConfig::parse_file_owned(path.as_ref())
                    .map_err(|e| LoadError::Hocon(e.to_string()))?,
            }
            .resolve()?,
        )
    }

    /// Parse without resolving substitutions, for selection before resolution.
    pub fn from_string_unresolved(input: &str) -> Result<Self, LoadError> {
        Self::from_config(Config::from_string_unresolved(input)?)
    }

    /// Parse a file and its relative includes without resolving substitutions.
    pub fn from_file_unresolved(path: impl AsRef<Path>) -> Result<Self, LoadError> {
        Self::from_config(Config {
            inner: core::deferred::DeferredConfig::parse_file_owned(path.as_ref())
                .map_err(|e| LoadError::Hocon(e.to_string()))?,
        })
    }

    /// Split an existing config, preserving unresolved nodes and their history.
    pub fn from_config(original: Config) -> Result<Self, LoadError> {
        let projected = core::DimensionalConfig::from_config(original.inner.projection())
            .map_err(|e| LoadError::InvalidDimensions(e.to_string()))?;
        let mut base = original.inner.clone();
        if projected.dimension_available {
            base = base.without(&["dimensions".to_owned()]);
        }
        let items: Vec<_> = projected
            .items
            .into_iter()
            .map(|leaf| DimensionLeaf {
                value: original.inner.get_owned(&leaf.path),
                item: leaf.item,
                path: leaf.path,
            })
            .collect();
        for leaf in &items {
            let index = leaf
                .path
                .iter()
                .position(|s| s.contains("dimension:"))
                .expect("discovered dimension");
            base = base.without(&leaf.path[..=index]);
        }
        Ok(Self {
            original,
            base: Config { inner: base },
            dimensions: projected.dimensions,
            dimension_available: projected.dimension_available,
            items,
        })
    }
}

/// A reusable selection of dimension values.
pub struct DimensionalConfigSelector<'a> {
    config: &'a DimensionalConfig,
    values: HashMap<String, String>,
}

impl DimensionalConfigSelector<'_> {
    /// Set or replace a selected value; unknown names are ignored during matching.
    pub fn set(&mut self, key: impl Into<String>, value: impl Into<String>) -> &mut Self {
        self.values.insert(key.into(), value.into());
        self
    }

    /// Apply matching leaves in rank order, then resolve against the base.
    ///
    /// With no dimensions definition, returns the original config unchanged,
    /// including its resolution state.
    pub fn get_config(&self) -> Result<Config, LoadError> {
        if !self.config.dimension_available {
            return Ok(self.config.original.clone());
        }
        let selected = self
            .config
            .original
            .inner
            .select(&self.values)
            .map_err(|e| LoadError::Config(e.to_string()))?;
        let resolved = selected
            .resolve_core()
            .map_err(|e| LoadError::Config(e.to_string()))?;
        Ok(Config {
            inner: core::deferred::DeferredConfig::from_resolved(&resolved),
        })
    }
}

/// The ordered `dimension-keys` and list-valued `available-dimensions` entries.
///
/// As in Java's `DefinedDimensions` setters, the two collections need not agree.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DefinedDimensions {
    /// Dimension names in precedence order.
    pub dimension_keys: Vec<String>,
    /// Allowed values for each dimension, in index order.
    pub available_dimensions: HashMap<String, Vec<String>>,
}

/// Invalid input that Java would otherwise fail on while building an index or parsing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DimensionError {
    /// The path has no `dimension:` prefix.
    MissingPrefix,
    /// No quote terminates the pattern.
    MissingClosingQuote,
    /// A pattern pair lacks a key/value separator or usable value.
    InvalidPair(String),
    /// A supplied declared dimension has no available-values list.
    MissingAvailableDimension(String),
}

impl fmt::Display for DimensionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingPrefix => write!(f, "missing dimension: prefix"),
            Self::MissingClosingQuote => write!(f, "missing closing quote"),
            Self::InvalidPair(pair) => write!(f, "invalid dimension pair: {pair:?}"),
            Self::MissingAvailableDimension(key) => {
                write!(f, "missing available dimensions for {key:?}")
            }
        }
    }
}
impl Error for DimensionError {}

impl DefinedDimensions {
    /// Java `DimensionalConfig.buildIndex`: absent and unknown values map to None.
    /// A supplied declared key with no available list is an error (Java throws).
    pub fn build_index(
        &self,
        values: &HashMap<String, String>,
    ) -> Result<Vec<Option<usize>>, DimensionError> {
        self.dimension_keys
            .iter()
            .map(|key| match values.get(key) {
                None => Ok(None),
                Some(value) => self
                    .available_dimensions
                    .get(key)
                    .ok_or_else(|| DimensionError::MissingAvailableDimension(key.clone()))
                    .map(|available| available.iter().position(|v| v == value)),
            })
            .collect()
    }
}

/// A parsed pattern and its Java-compatible index and specificity rank.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DimensionItem {
    pattern: String,
    dimension_index: Vec<Option<usize>>,
    rank: usize,
}

impl DimensionItem {
    /// Parse a flattened leaf path, using the first `dimension:` and following quote,
    /// exactly as Java `DimensionalConfig.parseDimension` does.
    pub fn parse(path: &str, dimensions: &DefinedDimensions) -> Result<Self, DimensionError> {
        let start = path
            .find("dimension:")
            .ok_or(DimensionError::MissingPrefix)?
            + "dimension:".len();
        let rest = &path[start..];
        let end = rest.find('"').ok_or(DimensionError::MissingClosingQuote)?;
        let pattern = &rest[..end];
        let mut values = HashMap::new();
        // Java String.split removes trailing empty fields (except for empty input).
        let pairs: Vec<_> = if pattern.is_empty() {
            vec![""]
        } else {
            pattern.split(';').collect()
        };
        for pair in pairs
            .into_iter()
            .rev()
            .skip_while(|p| p.is_empty())
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
        {
            let mut parts: Vec<_> = pair.split('=').collect();
            if !pair.is_empty() {
                while parts.last() == Some(&"") {
                    parts.pop();
                }
            }
            if parts.len() < 2 {
                return Err(DimensionError::InvalidPair(pair.to_owned()));
            }
            values.insert(parts[0].to_owned(), parts[1].to_owned());
        }
        // Java splitting an empty string yields one empty pair, not zero pairs.
        if pattern.is_empty() {
            return Err(DimensionError::InvalidPair(String::new()));
        }
        Ok(Self::new(
            pattern.to_owned(),
            dimensions.build_index(&values)?,
        ))
    }

    /// Construct an item from a precomputed index, as Java's DimensionItem does.
    pub fn new(pattern: String, dimension_index: Vec<Option<usize>>) -> Self {
        let n = dimension_index.len();
        let rank = dimension_index
            .iter()
            .enumerate()
            .filter(|(_, value)| value.is_some())
            .map(|(i, _)| (n - i) * n + i + 1)
            .sum();
        Self {
            pattern,
            dimension_index,
            rank,
        }
    }

    /// Original pattern text following `dimension:`.
    pub fn pattern(&self) -> &str {
        &self.pattern
    }
    /// Pattern value indexes; `None` is a wildcard.
    pub fn dimension_index(&self) -> &[Option<usize>] {
        &self.dimension_index
    }
    /// Java-compatible additive precedence rank; higher ranks apply later.
    pub fn rank(&self) -> usize {
        self.rank
    }

    /// Java `DimensionItem.match`: unconstrained pattern positions are wildcards.
    /// A differently sized index is rejected rather than throwing or ignoring entries.
    pub fn matches(&self, selected: &[Option<usize>]) -> bool {
        self.dimension_index.len() == selected.len()
            && self
                .dimension_index
                .iter()
                .zip(selected)
                .all(|(pattern, selected)| pattern.is_none() || pattern == selected)
    }
}
