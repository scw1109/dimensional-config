use dimensional_config::core::{self, FormatAdapter, Value};
use napi::bindgen_prelude::*;
use napi_derive::napi;
use std::collections::HashMap;
use std::path::Path;

fn error(e: impl std::fmt::Display) -> Error {
    Error::from_reason(e.to_string())
}
fn adapter(format: Option<String>) -> Result<Box<dyn FormatAdapter>> {
    match format.as_deref().unwrap_or("hocon") {
        "hocon" => Ok(Box::new(core::HoconAdapter)),
        "json" => Ok(Box::new(core::JsonAdapter)),
        "toml" => Ok(Box::new(core::TomlAdapter)),
        "yaml" => Ok(Box::new(core::YamlAdapter)),
        _ => Err(error("unknown format (expected hocon, json, toml or yaml)")),
    }
}
#[napi]
pub struct DimensionalConfig {
    config: core::DimensionalConfig,
}
#[napi]
impl DimensionalConfig {
    #[napi(factory)]
    pub fn from_string(input: String, format: Option<String>) -> Result<Self> {
        let parsed = adapter(format)?.parse(&input).map_err(error)?;
        Ok(Self {
            config: core::DimensionalConfig::from_config(parsed).map_err(error)?,
        })
    }
    #[napi(factory)]
    pub fn from_file(path: String, format: Option<String>) -> Result<Self> {
        let parsed = adapter(format)?
            .parse_file(Path::new(&path))
            .map_err(error)?;
        Ok(Self {
            config: core::DimensionalConfig::from_config(parsed).map_err(error)?,
        })
    }
    #[napi]
    pub fn selector(&self) -> Selector {
        Selector {
            config: self.config.clone(),
            values: HashMap::new(),
        }
    }
}
#[napi]
pub struct Selector {
    config: core::DimensionalConfig,
    values: HashMap<String, String>,
}
#[napi]
impl Selector {
    #[napi]
    pub fn set(&mut self, key: String, value: String) {
        self.values.insert(key, value);
    }
    #[napi]
    pub fn get_config(&self) -> Result<Config> {
        let mut selector = self.config.selector();
        for (key, value) in &self.values {
            selector.set(key, value);
        }
        Ok(Config {
            config: selector.get_config().map_err(error)?,
        })
    }
}
#[napi]
pub struct Config {
    config: core::Config,
}
#[napi]
impl Config {
    #[napi]
    pub fn get_string(&self, path: String) -> Result<String> {
        self.config
            .get_string(&path.split('.').collect::<Vec<_>>())
            .map_err(error)
    }
    #[napi]
    pub fn get_i64(&self, path: String) -> Result<BigInt> {
        let value = self
            .config
            .get_i64(&path.split('.').collect::<Vec<_>>())
            .map_err(error)?;
        Ok(value.into())
    }
    #[napi]
    pub fn get_f64(&self, path: String) -> Result<f64> {
        self.config
            .get_f64(&path.split('.').collect::<Vec<_>>())
            .map_err(error)
    }
    #[napi]
    pub fn get_bool(&self, path: String) -> Result<bool> {
        self.config
            .get_bool(&path.split('.').collect::<Vec<_>>())
            .map_err(error)
    }
    #[napi]
    pub fn to_object(&self) -> Result<serde_json::Value> {
        convert(&Value::Object(self.config.root().clone()))
    }
}
fn convert(value: &Value) -> Result<serde_json::Value> {
    Ok(match value {
        Value::Null => serde_json::Value::Null,
        Value::Bool(v) => (*v).into(),
        Value::String(v) => v.clone().into(),
        Value::Number(v) => {
            let number: serde_json::Number = v.parse().map_err(error)?;
            if let Some(i) = number.as_i64() {
                if i.unsigned_abs() > 9_007_199_254_740_991 {
                    return Err(error("integer outside JavaScript safe range"));
                }
            } else if let Some(u) = number.as_u64() {
                if u > 9_007_199_254_740_991 {
                    return Err(error("integer outside JavaScript safe range"));
                }
            }
            number.into()
        }
        Value::Array(values) => {
            serde_json::Value::Array(values.iter().map(convert).collect::<Result<_>>()?)
        }
        Value::Object(object) => {
            let mut result = serde_json::Map::new();
            for (key, value) in object.iter() {
                result.insert(key.to_owned(), convert(value)?);
            }
            serde_json::Value::Object(result)
        }
    })
}
