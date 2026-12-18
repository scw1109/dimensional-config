//! Core dimension model. See `rust/SPEC.md` for the Java reference behavior.
//!
//! This module does not load configuration; callers supply the ordered keys and
//! list-valued entries from the `dimensions` object.

use std::collections::HashMap;
use std::error::Error;
use std::fmt;

/// The ordered `dimension-keys` and list-valued `available-dimensions` entries.
///
/// As in Java's `DefinedDimensions` setters, the two collections need not agree.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DefinedDimensions {
    pub dimension_keys: Vec<String>,
    pub available_dimensions: HashMap<String, Vec<String>>,
}

/// Invalid input that Java would otherwise fail on while building an index or parsing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DimensionError {
    MissingPrefix,
    MissingClosingQuote,
    InvalidPair(String),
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

    pub fn pattern(&self) -> &str {
        &self.pattern
    }
    pub fn dimension_index(&self) -> &[Option<usize>] {
        &self.dimension_index
    }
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
