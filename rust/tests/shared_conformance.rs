#![cfg(all(feature = "json", feature = "toml", feature = "yaml"))]

use dimensional_config::core::{
    DimensionalConfig, FormatAdapter, HoconAdapter, JsonAdapter, TomlAdapter, Value, YamlAdapter,
};
use serde_json::{json, Value as Json};
use std::path::Path;

fn to_json(value: &Value) -> Json {
    match value {
        Value::Null => Json::Null,
        Value::Bool(value) => json!(value),
        Value::Number(value) => serde_json::from_str(value).unwrap(),
        Value::String(value) => json!(value),
        Value::Array(values) => Json::Array(values.iter().map(to_json).collect()),
        Value::Object(values) => Json::Object(
            values
                .iter()
                .map(|(key, value)| (key.to_owned(), to_json(value)))
                .collect(),
        ),
    }
}

#[test]
fn shared_corpus_all_cases_zero_skipped() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../tests/conformance");
    let cases: Json =
        serde_json::from_str(&std::fs::read_to_string(root.join("cases.json")).unwrap()).unwrap();
    assert_eq!(cases.as_array().unwrap().len(), 10);
    let mut seen = std::collections::HashSet::new();
    for case in cases.as_array().unwrap() {
        let id = case["id"].as_str().unwrap();
        assert!(seen.insert(id), "duplicate case ID: {id}");
        let adapter: Box<dyn FormatAdapter> = match case["format"].as_str().unwrap() {
            "hocon" => Box::new(HoconAdapter),
            "json" => Box::new(JsonAdapter),
            "toml" => Box::new(TomlAdapter),
            "yaml" => Box::new(YamlAdapter),
            format => panic!("{id}: unsupported format {format}"),
        };
        let result = adapter
            .parse_file(&root.join(case["fixture"].as_str().unwrap()))
            .and_then(DimensionalConfig::from_config)
            .and_then(|config| {
                let mut selector = config.selector();
                for (key, value) in case["selector"].as_object().unwrap() {
                    selector.set(key, value.as_str().unwrap());
                }
                selector.get_config()
            });
        if let Some(expected_error) = case.get("error_contains") {
            let error = result.unwrap_err().to_string().to_lowercase();
            assert!(
                expected_error
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|text| error.contains(&text.as_str().unwrap().to_lowercase())),
                "{id}: {error}"
            );
            continue;
        }
        let config = result.unwrap_or_else(|error| panic!("{id}: {error}"));
        let actual = to_json(&Value::Object(config.root().clone()));
        if id == "typed-getters" {
            assert_eq!(
                config.get_string(&["text"]).unwrap(),
                case["expected"]["text"].as_str().unwrap()
            );
            assert_eq!(
                config.get_i64(&["count"]).unwrap(),
                case["expected"]["count"].as_i64().unwrap()
            );
            assert_eq!(
                config.get_f64(&["ratio"]).unwrap(),
                case["expected"]["ratio"].as_f64().unwrap()
            );
            assert_eq!(
                config.get_bool(&["enabled"]).unwrap(),
                case["expected"]["enabled"].as_bool().unwrap()
            );
        }
        if let Some(check) = case.get("getter_error") {
            let path = check["path"].as_str().unwrap();
            assert!(
                config
                    .get_i64(&[path])
                    .unwrap_err()
                    .to_string()
                    .contains(check["contains"].as_str().unwrap()),
                "{id}"
            );
        }
        if let Some(expected) = case.get("expected") {
            assert_eq!(&actual, expected, "{id}");
        } else {
            assert!(
                case["expected_any"].as_array().unwrap().contains(&actual),
                "{id}: {actual}"
            );
        }
    }
}
