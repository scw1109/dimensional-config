use super::{Config, Error, FormatAdapter, Object, Value};
use std::path::Path;

fn read_file(adapter: &impl FormatAdapter, path: &Path, format: &str) -> Result<Config, Error> {
    let input = std::fs::read_to_string(path)
        .map_err(|e| Error(format!("{format} file {}: {e}", path.display())))?;
    adapter
        .parse(&input)
        .map_err(|e| Error(format!("{}: {e}", path.display())))
}

fn root(value: Value, format: &str) -> Result<Config, Error> {
    match value {
        Value::Object(object) => Ok(Config::new(object)),
        _ => Err(Error(format!(
            "{format} at line 1 column 1: root must be an object"
        ))),
    }
}

/// JSON parser producing resolved core values.
#[cfg(feature = "json")]
#[derive(Clone, Copy, Debug, Default)]
pub struct JsonAdapter;

#[cfg(feature = "json")]
impl FormatAdapter for JsonAdapter {
    fn parse(&self, input: &str) -> Result<Config, Error> {
        fn convert(value: serde_json::Value) -> Value {
            match value {
                serde_json::Value::Null => Value::Null,
                serde_json::Value::Bool(v) => Value::Bool(v),
                serde_json::Value::Number(v) => Value::Number(v.to_string()),
                serde_json::Value::String(v) => Value::String(v),
                serde_json::Value::Array(v) => Value::Array(v.into_iter().map(convert).collect()),
                serde_json::Value::Object(v) => {
                    let mut object = Object::new();
                    for (key, value) in v {
                        object.insert(key, convert(value));
                    }
                    Value::Object(object)
                }
            }
        }
        let value = serde_json::from_str(input).map_err(|e| Error(format!("JSON: {e}")))?;
        root(convert(value), "JSON")
    }

    fn parse_file(&self, path: &Path) -> Result<Config, Error> {
        read_file(self, path, "JSON")
    }
}

/// TOML parser producing resolved core values.
#[cfg(feature = "toml")]
#[derive(Clone, Copy, Debug, Default)]
pub struct TomlAdapter;

#[cfg(feature = "toml")]
impl FormatAdapter for TomlAdapter {
    fn parse(&self, input: &str) -> Result<Config, Error> {
        fn convert(value: toml::Value) -> Value {
            match value {
                toml::Value::String(v) => Value::String(v),
                toml::Value::Integer(v) => Value::Number(v.to_string()),
                toml::Value::Float(v) => Value::Number(v.to_string()),
                toml::Value::Boolean(v) => Value::Bool(v),
                toml::Value::Datetime(v) => Value::String(v.to_string()),
                toml::Value::Array(v) => Value::Array(v.into_iter().map(convert).collect()),
                toml::Value::Table(v) => {
                    let mut object = Object::new();
                    for (key, value) in v {
                        object.insert(key, convert(value));
                    }
                    Value::Object(object)
                }
            }
        }
        let value = input
            .parse::<toml::Value>()
            .map_err(|e| Error(format!("TOML: {e}")))?;
        root(convert(value), "TOML")
    }

    fn parse_file(&self, path: &Path) -> Result<Config, Error> {
        read_file(self, path, "TOML")
    }
}

/// YAML parser producing resolved core values.
#[cfg(feature = "yaml")]
#[derive(Clone, Copy, Debug, Default)]
pub struct YamlAdapter;

#[cfg(feature = "yaml")]
impl FormatAdapter for YamlAdapter {
    fn parse(&self, input: &str) -> Result<Config, Error> {
        use serde::Deserialize;
        let mut documents = serde_yaml::Deserializer::from_str(input);
        let first = documents
            .next()
            .ok_or_else(|| Error("YAML at line 1 column 1: empty document".into()))?;
        let value = yaml::Node::deserialize(first).map_err(yaml_error)?;
        if let Some(second) = documents.next() {
            let error = match yaml::RejectDocument::deserialize(second) {
                Err(error) => error,
                Ok(_) => unreachable!("RejectDocument always fails"),
            };
            return Err(yaml_error(error));
        }
        root(value.0, "YAML")
    }

    fn parse_file(&self, path: &Path) -> Result<Config, Error> {
        read_file(self, path, "YAML")
    }
}

#[cfg(feature = "yaml")]
fn yaml_error(e: serde_yaml::Error) -> Error {
    if let Some(location) = e.location() {
        Error(format!(
            "YAML at line {} column {}: {e}",
            location.line(),
            location.column()
        ))
    } else {
        Error(format!("YAML: {e} (position unavailable)"))
    }
}

#[cfg(feature = "yaml")]
mod yaml {
    use super::{Object, Value};
    use serde::de::{self, Deserialize, Deserializer, MapAccess, SeqAccess, Visitor};
    use std::fmt;

    pub(super) struct Node(pub Value);
    pub(super) struct RejectDocument;
    struct Key(String);
    struct KeyVisitor;
    struct NodeVisitor;

    impl<'de> Deserialize<'de> for RejectDocument {
        fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
            struct RejectVisitor;
            impl Visitor<'_> for RejectVisitor {
                type Value = RejectDocument;
                fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                    f.write_str("only one YAML document")
                }
            }
            d.deserialize_any(RejectVisitor)
        }
    }
    impl<'de> Deserialize<'de> for Key {
        fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
            d.deserialize_any(KeyVisitor)
        }
    }
    impl Visitor<'_> for KeyVisitor {
        type Value = Key;
        fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.write_str("a string mapping key")
        }
        fn visit_str<E: de::Error>(self, v: &str) -> Result<Key, E> {
            Ok(Key(v.to_owned()))
        }
        fn visit_string<E: de::Error>(self, v: String) -> Result<Key, E> {
            Ok(Key(v))
        }
    }
    impl<'de> Deserialize<'de> for Node {
        fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
            d.deserialize_any(NodeVisitor)
        }
    }
    impl<'de> Visitor<'de> for NodeVisitor {
        type Value = Node;
        fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.write_str("an untagged configuration value")
        }
        fn visit_unit<E: de::Error>(self) -> Result<Node, E> {
            Ok(Node(Value::Null))
        }
        fn visit_bool<E: de::Error>(self, v: bool) -> Result<Node, E> {
            Ok(Node(Value::Bool(v)))
        }
        fn visit_i64<E: de::Error>(self, v: i64) -> Result<Node, E> {
            Ok(Node(Value::Number(v.to_string())))
        }
        fn visit_u64<E: de::Error>(self, v: u64) -> Result<Node, E> {
            Ok(Node(Value::Number(v.to_string())))
        }
        fn visit_f64<E: de::Error>(self, v: f64) -> Result<Node, E> {
            Ok(Node(Value::Number(v.to_string())))
        }
        fn visit_str<E: de::Error>(self, v: &str) -> Result<Node, E> {
            Ok(Node(Value::String(v.to_owned())))
        }
        fn visit_string<E: de::Error>(self, v: String) -> Result<Node, E> {
            Ok(Node(Value::String(v)))
        }
        fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Node, A::Error> {
            let mut values = Vec::new();
            while let Some(Node(value)) = seq.next_element()? {
                values.push(value);
            }
            Ok(Node(Value::Array(values)))
        }
        fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Node, A::Error> {
            let mut object = Object::new();
            while let Some((Key(key), Node(value))) = map.next_entry()? {
                if object.insert(key.clone(), value).is_some() {
                    return Err(de::Error::custom(format!("duplicate key {key:?}")));
                }
            }
            Ok(Node(Value::Object(object)))
        }
    }
}
