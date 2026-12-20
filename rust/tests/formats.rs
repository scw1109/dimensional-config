#[cfg(all(
    feature = "hocon",
    feature = "json",
    feature = "toml",
    feature = "yaml"
))]
use dimensional_config::core::DimensionalConfig;
#[cfg(any(
    feature = "hocon",
    feature = "json",
    feature = "toml",
    feature = "yaml"
))]
use dimensional_config::core::FormatAdapter;

#[cfg(all(
    feature = "hocon",
    feature = "json",
    feature = "toml",
    feature = "yaml"
))]
#[test]
fn four_formats_select_identical_values() {
    use dimensional_config::core::{
        HoconAdapter, JsonAdapter, Object, TomlAdapter, Value, YamlAdapter,
    };
    fn equal_objects(a: &Object, b: &Object) -> bool {
        a.iter().count() == b.iter().count()
            && a.iter()
                .all(|(key, value)| b.get(key).is_some_and(|other| equal(value, other)))
    }
    fn equal(a: &Value, b: &Value) -> bool {
        match (a, b) {
            (Value::Object(a), Value::Object(b)) => equal_objects(a, b),
            (Value::Array(a), Value::Array(b)) => {
                a.len() == b.len() && a.iter().zip(b).all(|(a, b)| equal(a, b))
            }
            _ => a == b,
        }
    }
    let inputs: [(&dyn FormatAdapter, &str); 4] = [
        (
            &HoconAdapter,
            include_str!("fixtures/formats/conformance.conf"),
        ),
        (
            &JsonAdapter,
            include_str!("fixtures/formats/conformance.json"),
        ),
        (
            &TomlAdapter,
            include_str!("fixtures/formats/conformance.toml"),
        ),
        (
            &YamlAdapter,
            include_str!("fixtures/formats/conformance.yaml"),
        ),
    ];
    let configs: Vec<_> = inputs
        .iter()
        .map(|(adapter, input)| {
            DimensionalConfig::from_config(adapter.parse(input).unwrap()).unwrap()
        })
        .collect();
    for (env, region, expected_name, expected_port) in [
        ("dev", "us", "base", 8000),
        ("prod", "us", "production", 8000),
        ("dev", "eu", "base", 9000),
        ("prod", "eu", "combined", 9000),
    ] {
        let selected: Vec<_> = configs
            .iter()
            .map(|config| {
                config
                    .selector()
                    .set("env", env)
                    .set("region", region)
                    .get_config()
                    .unwrap()
            })
            .collect();
        for actual in &selected {
            assert!(equal_objects(actual.root(), selected[0].root()));
            assert_eq!(actual.get_string(&["app", "name"]).unwrap(), expected_name);
            assert_eq!(actual.get_i64(&["app", "port"]).unwrap(), expected_port);
            assert!(actual.get_bool(&["app", "enabled"]).unwrap());
            assert_eq!(
                actual.get_string(&["app", "nested", "keep"]).unwrap(),
                "retained"
            );
            assert_eq!(
                actual.get(&["app", "tags"]),
                selected[0].get(&["app", "tags"])
            );
            assert_eq!(
                actual.get(&["app", "nested", "chosen"]),
                selected[0].get(&["app", "nested", "chosen"])
            );
        }
    }
}

#[cfg(feature = "json")]
#[test]
fn json_errors_and_values() {
    use dimensional_config::core::{JsonAdapter, Value};
    let error = JsonAdapter.parse("{\n \"x\": }").unwrap_err().to_string();
    assert!(
        error.contains("JSON") && error.contains("line 2") && error.contains("column"),
        "{error}"
    );
    let config = JsonAdapter
        .parse(r#"{"large":123456789012345678901234567890,"null":null,"object":{"a.b":true}}"#)
        .unwrap();
    assert_eq!(
        config.get(&["large"]),
        Some(&Value::Number("123456789012345678901234567890".into()))
    );
    assert_eq!(config.get(&["null"]), Some(&Value::Null));
    assert_eq!(config.get(&["object", "a.b"]), Some(&Value::Bool(true)));
    assert!(JsonAdapter
        .parse("[]")
        .unwrap_err()
        .to_string()
        .contains("root must be an object"));
    assert!(JsonAdapter
        .parse_file(std::path::Path::new(
            "tests/fixtures/formats/conformance.json"
        ))
        .is_ok());
}

#[cfg(feature = "toml")]
#[test]
fn toml_errors_and_values() {
    use dimensional_config::core::TomlAdapter;
    let error = TomlAdapter.parse("x = 1\ny = [").unwrap_err().to_string();
    assert!(
        error.contains("TOML") && error.contains("line 2") && error.contains("column"),
        "{error}"
    );
    let config = TomlAdapter
        .parse("date = 1979-05-27\nratio = 1.25\n")
        .unwrap();
    assert_eq!(config.get_string(&["date"]).unwrap(), "1979-05-27");
    assert_eq!(config.get_f64(&["ratio"]).unwrap(), 1.25);
    assert!(TomlAdapter
        .parse_file(std::path::Path::new(
            "tests/fixtures/formats/conformance.toml"
        ))
        .is_ok());
}

#[cfg(feature = "toml")]
#[test]
fn toml_documents_preserve_values_order_and_errors() {
    use dimensional_config::core::{TomlAdapter, Value};

    let config = TomlAdapter
        .parse(
            r#"title = "hello"
count = 42
enabled = true
date = 1979-05-27T07:32:00Z
values = [1, 2, 3]
inline = { first = "one", second = "two" }
[section]
"literal.dot" = "quoted"
nested.key = "value"
"#,
        )
        .unwrap();
    assert_eq!(
        config.root().iter().map(|(key, _)| key).collect::<Vec<_>>(),
        vec!["title", "count", "enabled", "date", "values", "inline", "section"]
    );
    assert_eq!(config.get_string(&["title"]).unwrap(), "hello");
    assert_eq!(config.get_i64(&["count"]).unwrap(), 42);
    assert!(config.get_bool(&["enabled"]).unwrap());
    assert_eq!(
        config.get_string(&["date"]).unwrap(),
        "1979-05-27T07:32:00Z"
    );
    assert_eq!(
        config.get(&["values"]),
        Some(&Value::Array(vec![
            Value::Number("1".into()),
            Value::Number("2".into()),
            Value::Number("3".into())
        ]))
    );
    assert_eq!(config.get_string(&["inline", "second"]).unwrap(), "two");
    assert_eq!(
        config.get_string(&["section", "literal.dot"]).unwrap(),
        "quoted"
    );
    assert_eq!(
        config.get_string(&["section", "nested", "key"]).unwrap(),
        "value"
    );
    assert!(TomlAdapter
        .parse("")
        .unwrap()
        .root()
        .iter()
        .next()
        .is_none());
    for input in ["42", "[1, 2]", "key = 1\nkey = 2", "key = ["] {
        assert!(TomlAdapter.parse(input).is_err(), "{input}");
    }
}

#[cfg(all(feature = "json", feature = "toml", feature = "yaml"))]
#[test]
fn non_hocon_file_errors_include_format_and_path() {
    use dimensional_config::core::{JsonAdapter, TomlAdapter, YamlAdapter};
    let invalid = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/formats/invalid.conf");
    let missing = invalid.join("missing");
    let adapters: [(&dyn FormatAdapter, &str); 3] = [
        (&JsonAdapter, "JSON"),
        (&TomlAdapter, "TOML"),
        (&YamlAdapter, "YAML"),
    ];
    for (adapter, format) in adapters {
        for path in [&invalid, &missing] {
            let error = adapter.parse_file(path).unwrap_err().to_string();
            assert!(error.contains(format), "{error}");
            assert!(error.contains(&path.display().to_string()), "{error}");
        }
    }
}

#[cfg(feature = "yaml")]
#[test]
fn yaml_errors_and_values() {
    use dimensional_config::core::{Value, YamlAdapter};
    let error = YamlAdapter.parse("x: 1\ny: [\n").unwrap_err().to_string();
    assert!(
        error.contains("YAML") && error.contains("line") && error.contains("column"),
        "{error}"
    );
    let config = YamlAdapter.parse("x: null\ny: [true, 2, text]").unwrap();
    assert_eq!(config.get(&["x"]), Some(&Value::Null));
    for input in [
        "1: value",
        "x: !tag value",
        "x: 1\nx: 2",
        "x: 1\n---\ny: 2\n",
    ] {
        let error = YamlAdapter.parse(input).unwrap_err().to_string();
        assert!(
            error.contains("YAML") && error.contains("line") && error.contains("column"),
            "{error}"
        );
    }
    assert!(YamlAdapter
        .parse_file(std::path::Path::new(
            "tests/fixtures/formats/conformance.yaml"
        ))
        .is_ok());
}

#[cfg(feature = "hocon")]
#[test]
fn hocon_errors_name_format_and_position() {
    use dimensional_config::core::HoconAdapter;
    let error = HoconAdapter.parse("x = [").unwrap_err().to_string();
    assert!(error.contains("HOCON") && error.contains("1:"), "{error}");
}

#[cfg(feature = "hocon")]
#[test]
fn hocon_file_errors_include_path() {
    use dimensional_config::core::HoconAdapter;
    let fixture = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/formats/invalid.conf");
    let error = HoconAdapter.parse_file(&fixture).unwrap_err().to_string();
    assert!(
        error.contains("HOCON") && error.contains(&fixture.display().to_string()),
        "{error}"
    );
    assert!(error.contains("ParseError at "), "{error}");

    let missing = fixture.join("missing");
    let error = HoconAdapter.parse_file(&missing).unwrap_err().to_string();
    assert!(
        error.contains("HOCON") && error.contains(&missing.display().to_string()),
        "{error}"
    );
}
