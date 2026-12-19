use dimensional_config::core::{Config, Object, Value};
#[cfg(feature = "hocon")]
use dimensional_config::core::{FormatAdapter, HoconAdapter};

#[cfg(feature = "hocon")]
#[test]
fn adapter_preserves_order_types_and_literal_paths() {
    let config = HoconAdapter
        .parse(
            r#"first = 9007199254740993
            "a.b" { enabled = true, list = [null, 2, hello] }
            last = "3.5"
        "#,
        )
        .unwrap();
    assert_eq!(
        config.root().iter().map(|(k, _)| k).collect::<Vec<_>>(),
        ["first", "a.b", "last"]
    );
    assert_eq!(config.get_i64(&["first"]).unwrap(), 9_007_199_254_740_993);
    assert!(config.get_bool(&["a.b", "enabled"]).unwrap());
    assert_eq!(config.get_f64(&["last"]).unwrap(), 3.5);
    assert!(config.get(&["a", "b"]).is_none());
    assert_eq!(
        config.get(&["a.b", "list"]),
        Some(&Value::Array(vec![
            Value::Null,
            Value::Number("2".into()),
            Value::String("hello".into())
        ]))
    );
}

#[test]
fn fallback_merges_objects_and_preserves_priority_and_order() {
    let mut high_a = Object::new();
    high_a.insert("x".into(), Value::Number("1".into()));
    let mut high = Object::new();
    high.insert("a".into(), Value::Object(high_a));
    high.insert("b".into(), Value::Number("2".into()));
    let mut low_a = Object::new();
    low_a.insert("x".into(), Value::Number("3".into()));
    low_a.insert("y".into(), Value::Number("4".into()));
    let mut low_b = Object::new();
    low_b.insert("z".into(), Value::Number("5".into()));
    let mut low = Object::new();
    low.insert("a".into(), Value::Object(low_a));
    low.insert("b".into(), Value::Object(low_b));
    low.insert("c".into(), Value::Number("6".into()));
    let high = Config::new(high);
    let low = Config::new(low);
    let result = high.with_fallback(&low);
    assert_eq!(result.get_i64(&["a", "x"]).unwrap(), 1);
    assert_eq!(result.get_i64(&["a", "y"]).unwrap(), 4);
    assert_eq!(result.get_i64(&["b"]).unwrap(), 2);
    assert_eq!(
        result.root().iter().map(|(k, _)| k).collect::<Vec<_>>(),
        ["a", "b", "c"]
    );
    assert_eq!(
        result.get_config(&["a"]).unwrap().get_i64(&["y"]).unwrap(),
        4
    );
}

#[test]
fn object_replacement_does_not_change_order() {
    let mut object = Object::new();
    object.insert("x".into(), Value::Bool(true));
    object.insert("y".into(), Value::Null);
    assert_eq!(
        object.insert("x".into(), Value::Bool(false)),
        Some(Value::Bool(true))
    );
    let config = Config::new(object);
    assert!(!config.get_bool(&["x"]).unwrap());
    assert_eq!(
        config.root().iter().map(|(k, _)| k).collect::<Vec<_>>(),
        ["x", "y"]
    );
    assert!(config.get_string(&["missing"]).is_err());
}

#[cfg(feature = "hocon")]
#[test]
fn adapter_file_includes() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../legacy/src/test/resources/project1/project1.conf");
    let config = HoconAdapter.parse_file(&path).unwrap();
    assert!(!config.get_bool(&["app1", "enable"]).unwrap());
    assert!(!config.get_bool(&["app2", "enable"]).unwrap());
}

#[cfg(feature = "hocon")]
#[test]
fn core_selector_java_fixture_precedence_and_fallback() {
    use dimensional_config::core::DimensionalConfig;
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../legacy/src/test/resources/simple-dimensional-config.conf");
    let config = DimensionalConfig::from_config(HoconAdapter.parse_file(&path).unwrap()).unwrap();
    let selected = config
        .selector()
        .set("environment", "stage")
        .set("cluster", "east")
        .set("network", "internal")
        .get_config()
        .unwrap();
    assert_eq!(selected.get_string(&["key-k1"]).unwrap(), "internal-stage");
    assert_eq!(selected.get_string(&["testing", "a"]).unwrap(), "1");
    assert_eq!(selected.get_string(&["testing", "b"]).unwrap(), "4");
    assert_eq!(selected.get_string(&["testing", "c"]).unwrap(), "3");
    assert!(selected.get_bool(&["debug"]).unwrap());
}

#[test]
fn integer_access_retains_precision_and_matches_hocon_whole_decimals() {
    let mut root = Object::new();
    for (key, value) in [
        ("whole", "9007199254740993.0"),
        ("fractional", "4503599627370496.5"),
        ("min", "-9223372036854775808.0"),
        ("overflow", "9223372036854775808.0"),
        ("exponent", "1e3"),
        ("huge", "1e2147483647"),
        ("zero", "0e2147483647"),
    ] {
        root.insert(key.into(), Value::String(value.into()));
    }
    let config = Config::new(root);
    assert_eq!(config.get_i64(&["whole"]).unwrap(), 9_007_199_254_740_993);
    assert_eq!(config.get_i64(&["min"]).unwrap(), i64::MIN);
    assert_eq!(config.get_i64(&["exponent"]).unwrap(), 1000);
    assert_eq!(config.get_i64(&["zero"]).unwrap(), 0);
    for key in ["fractional", "overflow", "huge"] {
        assert!(config.get_i64(&[key]).is_err(), "{key}");
    }
}

#[cfg(feature = "hocon")]
#[test]
fn eager_core_adapter_cannot_replace_unresolved_selection() {
    let input = r#"
        dimensions { dimension-keys=[env], available-dimensions { env=[dev] } }
        "dimension:env=dev" { answer=42 }
        result=${answer}
    "#;
    assert!(HoconAdapter.parse(input).is_err());
    let legacy = dimensional_config::DimensionalConfig::from_string_unresolved(input).unwrap();
    assert_eq!(
        legacy
            .selector()
            .set("env", "dev")
            .get_config()
            .unwrap()
            .get_i64("result")
            .unwrap(),
        42
    );
}
