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

use hocon::HoconValue;
use std::collections::HashMap;
use std::error::Error;
use std::fmt;
use std::path::Path;

/// Format-independent ordered values and accessors.
pub mod core;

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

/// Configuration access without exposing the HOCON parser's types.
///
/// Internally this compatibility type still uses the HOCON implementation;
/// migrating its deferred operations to the core tree remains in progress.
#[derive(Clone, Debug, PartialEq)]
pub struct Config {
    inner: hocon::Config,
}

impl Config {
    /// Parse HOCON without resolving substitutions.
    pub fn from_string_unresolved(input: &str) -> Result<Self, LoadError> {
        let options = hocon::ParseOptions::defaults().with_resolve_substitutions(false);
        Ok(Self {
            inner: hocon::parse_string_with_options(input, options)
                .map_err(|e| LoadError::Hocon(e.to_string()))?,
        })
    }

    /// Return whether substitutions have been resolved.
    pub fn is_resolved(&self) -> bool {
        self.inner.is_resolved()
    }

    /// Return root keys in parser order.
    pub fn keys(&self) -> Vec<&str> {
        self.inner.keys()
    }

    /// Return whether a path exists.
    pub fn has(&self, path: &str) -> bool {
        self.inner.has(path)
    }

    /// Return an owned core value, or `None` if missing or unresolved.
    pub fn get(&self, path: &str) -> Option<core::Value> {
        self.inner
            .get(path)
            .and_then(|value| core::convert_value(value).ok())
    }

    /// Get a string, coercing scalar values as HOCON does.
    pub fn get_string(&self, path: &str) -> Result<String, LoadError> {
        self.inner
            .get_string(path)
            .map_err(|e| LoadError::Config(e.to_string()))
    }

    /// Get an integer.
    pub fn get_i64(&self, path: &str) -> Result<i64, LoadError> {
        self.inner
            .get_i64(path)
            .map_err(|e| LoadError::Config(e.to_string()))
    }

    /// Get a floating-point number.
    pub fn get_f64(&self, path: &str) -> Result<f64, LoadError> {
        self.inner
            .get_f64(path)
            .map_err(|e| LoadError::Config(e.to_string()))
    }

    /// Get a boolean.
    pub fn get_bool(&self, path: &str) -> Result<bool, LoadError> {
        self.inner
            .get_bool(path)
            .map_err(|e| LoadError::Config(e.to_string()))
    }

    /// Return an object as a configuration.
    pub fn get_config(&self, path: &str) -> Result<Self, LoadError> {
        Ok(Self {
            inner: self
                .inner
                .get_config(path)
                .map_err(|e| LoadError::Config(e.to_string()))?,
        })
    }

    /// Return an owned list.
    pub fn get_list(&self, path: &str) -> Result<Vec<core::Value>, LoadError> {
        self.inner
            .get_list(path)
            .map_err(|e| LoadError::Config(e.to_string()))?
            .iter()
            .map(|value| core::convert_value(value).map_err(|e| LoadError::Config(e.to_string())))
            .collect()
    }

    /// Resolve substitutions against this configuration.
    pub fn resolve(&self) -> Result<Self, LoadError> {
        Ok(Self {
            inner: self
                .inner
                .resolve(hocon::ResolveOptions::defaults())
                .map_err(|e| LoadError::Hocon(e.to_string()))?,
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
                .copy_segments_to(source, &target.inner, destination)
                .map_err(|e| LoadError::Config(e.to_string()))?,
        })
    }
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
        Self::from_config(Config {
            inner: hocon::parse(input).map_err(|e| LoadError::Hocon(e.to_string()))?,
        })
    }

    /// Parse a HOCON file with relative includes, resolving before selection.
    pub fn from_file(path: impl AsRef<Path>) -> Result<Self, LoadError> {
        Self::from_config(Config {
            inner: hocon::parse_file(path).map_err(|e| LoadError::Hocon(e.to_string()))?,
        })
    }

    /// Parse without resolving substitutions, for selection before resolution.
    pub fn from_string_unresolved(input: &str) -> Result<Self, LoadError> {
        Self::from_config(Config {
            inner: hocon::parse_string_with_options(
                input,
                hocon::ParseOptions::defaults().with_resolve_substitutions(false),
            )
            .map_err(|e| LoadError::Hocon(e.to_string()))?,
        })
    }

    /// Parse a file and its relative includes without resolving substitutions.
    pub fn from_file_unresolved(path: impl AsRef<Path>) -> Result<Self, LoadError> {
        Self::from_config(Config {
            inner: hocon::parse_file_with_options(
                path,
                hocon::ParseOptions::defaults().with_resolve_substitutions(false),
            )
            .map_err(|e| LoadError::Hocon(e.to_string()))?,
        })
    }

    /// Split an existing config, preserving unresolved nodes and their history.
    pub fn from_config(original: Config) -> Result<Self, LoadError> {
        let definition = original.inner.get("dimensions");
        if definition.is_none_or(HoconValue::is_null) {
            return Ok(Self {
                base: original.clone(),
                original,
                dimensions: DefinedDimensions::default(),
                dimension_available: false,
                items: vec![],
            });
        }
        let object = definition
            .and_then(HoconValue::as_object)
            .ok_or_else(|| LoadError::InvalidDimensions("dimensions must be an object".into()))?;
        let mut dimensions = DefinedDimensions::default();
        if let Some(keys) = object.get("dimension-keys") {
            dimensions.dimension_keys = string_list(keys)?;
        }
        if let Some(available) = object.get("available-dimensions") {
            let available = available.as_object().ok_or_else(|| {
                LoadError::InvalidDimensions("available-dimensions must be an object".into())
            })?;
            for (key, value) in available {
                if value.as_array().is_some() {
                    dimensions
                        .available_dimensions
                        .insert(key.clone(), string_list(value)?);
                }
            }
        }
        let mut root = original
            .inner
            .keys()
            .into_iter()
            .map(|key| {
                (
                    key.to_owned(),
                    original
                        .inner
                        .get(&format!(
                            "\"{}\"",
                            key.replace('\\', "\\\\").replace('"', "\\\"")
                        ))
                        .expect("key from config")
                        .clone(),
                )
            })
            .collect();
        let mut items = Vec::new();
        strip(&mut root, &mut Vec::new(), &dimensions, &mut items)?;
        let mut base = original.inner.without_segments(&["dimensions".to_string()]);
        for leaf in &items {
            let index = leaf
                .path
                .iter()
                .position(|s| s.contains("dimension:"))
                .expect("discovered dimension");
            base = base.without_segments(&leaf.path[..=index]);
        }
        items.sort_by_key(|leaf| leaf.item.rank());
        Ok(Self {
            original,
            base: Config { inner: base },
            dimensions,
            dimension_available: true,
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
        let index = self.config.dimensions.build_index(&self.values)?;
        let mut overlay = hocon::Config::new(Default::default());
        for leaf in &self.config.items {
            if leaf.item.matches(&index) {
                let mut destination = leaf.path.clone();
                let expected = format!("dimension:{}", leaf.item.pattern());
                let Some(position) = destination.iter().position(|s| s == &expected) else {
                    continue;
                };
                destination.remove(position);
                overlay = self
                    .config
                    .original
                    .inner
                    .copy_segments_to(&leaf.path, &overlay, &destination)
                    .map_err(|e| LoadError::Config(e.to_string()))?;
            }
        }
        Ok(Config {
            inner: overlay
                .with_fallback(&self.config.base.inner)
                .resolve(hocon::ResolveOptions::defaults())
                .map_err(|e| LoadError::Hocon(e.to_string()))?,
        })
    }
}

fn string_list(value: &HoconValue) -> Result<Vec<String>, LoadError> {
    value
        .as_array()
        .ok_or_else(|| LoadError::InvalidDimensions("expected list".into()))?
        .iter()
        .map(|v| match v {
            HoconValue::Scalar(s) if !v.is_null() => Ok(s.raw.clone()),
            _ => Err(LoadError::InvalidDimensions("expected string list".into())),
        })
        .collect()
}

fn strip(
    map: &mut hocon_map::Map,
    path: &mut Vec<String>,
    dimensions: &DefinedDimensions,
    items: &mut Vec<DimensionLeaf>,
) -> Result<(), LoadError> {
    let keys: Vec<String> = map.keys().cloned().collect();
    for key in keys {
        path.push(key.clone());
        if key.contains("dimension:") {
            let value = map.get(&key).expect("existing key");
            let before = items.len();
            collect_leaves(value, path, dimensions, items)?;
            if items.len() > before {
                map.shift_remove(&key);
            }
        } else if let Some(HoconValue::Object(child)) = map.get_mut(&key) {
            strip(child, path, dimensions, items)?;
        }
        path.pop();
    }
    Ok(())
}

fn collect_leaves(
    value: &HoconValue,
    path: &mut Vec<String>,
    dimensions: &DefinedDimensions,
    items: &mut Vec<DimensionLeaf>,
) -> Result<(), LoadError> {
    if let HoconValue::Object(map) = value {
        for (key, child) in map {
            path.push(key.clone());
            collect_leaves(child, path, dimensions, items)?;
            path.pop();
        }
    } else if !value.is_null() {
        let segment = path
            .iter()
            .find(|s| s.contains("dimension:"))
            .expect("dimension ancestor");
        if segment.contains('"') {
            return Err(LoadError::InvalidDimensions(
                "dimension path contains an escaped quote".into(),
            ));
        }
        let item = DimensionItem::parse(&format!("{segment}\""), dimensions)?;
        items.push(DimensionLeaf {
            item,
            path: path.clone(),
            value: core::convert_value(value).ok(),
        });
    }
    Ok(())
}

// HoconValue exposes IndexMap as its object representation.
mod hocon_map {
    pub(super) type Map = indexmap::IndexMap<String, hocon::HoconValue>;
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
