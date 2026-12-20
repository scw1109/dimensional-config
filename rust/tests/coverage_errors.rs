use dimensional_config::{Config, DimensionError, DimensionalConfig, LoadError};

#[test]
fn public_accessors_report_missing_and_wrong_types() {
    let selected = DimensionalConfig::from_string(
        r#"text = hello
           number = 1.5
           nested { key = value }
           empty = {}
           items = [1, 2]"#,
    )
    .unwrap()
    .selector()
    .get_config()
    .unwrap();

    assert_eq!(selected.get_f64("number").unwrap(), 1.5);
    assert_eq!(
        selected
            .get_config("nested")
            .unwrap()
            .get_string("key")
            .unwrap(),
        "value"
    );
    assert!(selected
        .get_config("text")
        .unwrap_err()
        .to_string()
        .contains("non-object"));
    assert!(selected
        .get_list("empty")
        .unwrap_err()
        .to_string()
        .contains("non-list"));
    assert!(selected
        .get_list("text")
        .unwrap_err()
        .to_string()
        .contains("non-list"));
    assert!(selected
        .get_i64("missing")
        .unwrap_err()
        .to_string()
        .contains("missing"));
    assert!(selected.get_i64("nested").is_err());
    assert!(selected.get_f64("nested").is_err());
    assert!(selected.get_bool("nested").is_err());
    assert!(selected.get_string("nested").is_err());
    assert!(selected.get_list("items").is_ok());
}

#[test]
fn public_errors_are_displayable() {
    assert!(!Config::from_string_unresolved("a = [")
        .unwrap_err()
        .to_string()
        .is_empty());
    assert!(
        !DimensionalConfig::from_file("/definitely/missing/q25.conf")
            .unwrap_err()
            .to_string()
            .is_empty()
    );
    assert_eq!(
        LoadError::InvalidDimensions("bad".into()).to_string(),
        "invalid dimensions: bad"
    );
    assert_eq!(
        LoadError::from(DimensionError::MissingPrefix).to_string(),
        "missing dimension: prefix"
    );
}
