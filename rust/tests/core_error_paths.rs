use dimensional_config::core::{
    deferred::{DeferredConfig, Expression},
    DimensionalConfig, FormatAdapter, HoconAdapter, Value,
};

#[test]
fn invalid_dimension_definitions_report_specific_errors() {
    for (input, expected) in [
        ("dimensions = 42", "dimensions must be an object"),
        (
            "dimensions { available-dimensions = 42 }",
            "available-dimensions must be an object",
        ),
        ("dimensions { dimension-keys = 42 }", "expected list"),
        (
            "dimensions { dimension-keys = [{x=1}] }",
            "expected scalar list",
        ),
        (
            "dimensions { available-dimensions { env = [{x=1}] } }",
            "expected scalar list",
        ),
    ] {
        let config = HoconAdapter.parse(input).unwrap();
        let error = DimensionalConfig::from_config(config).unwrap_err();
        assert!(error.to_string().contains(expected), "{input}: {error}");
    }
}

#[test]
fn owned_builder_reports_failed_assignments_and_include_cycles() {
    let mut config = DeferredConfig::parse_owned("x=1").unwrap();
    let before = config.clone();
    let error = config
        .assign(&[], Expression::Value(Value::Null))
        .unwrap_err();
    assert!(error.to_string().contains("assignment path is empty"));
    assert_eq!(config, before);

    let dir = tempfile::tempdir().unwrap();
    let first = dir.path().join("first.conf");
    let second = dir.path().join("second.conf");
    std::fs::write(&first, "include \"second.conf\"\n").unwrap();
    std::fs::write(&second, "include \"first.conf\"\n").unwrap();
    let error = DeferredConfig::parse_file_owned(&first).unwrap_err();
    assert!(error.to_string().contains("include cycle"), "{error}");
}
