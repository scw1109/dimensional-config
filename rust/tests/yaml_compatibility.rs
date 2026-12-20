#![cfg(feature = "yaml")]

use dimensional_config::core::{FormatAdapter, Value, YamlAdapter};

#[test]
fn scalar_forms_and_string_keys() {
    let config = YamlAdapter
        .parse("decimal: 12\nhex: 0x10\noctal: 0o17\nfloat: 1.5\nquoted: '12'\ntruth: true\nnothing: null\n")
        .unwrap();
    for (key, expected) in [
        ("decimal", "12"),
        ("hex", "16"),
        ("octal", "15"),
        ("float", "1.5"),
    ] {
        assert_eq!(config.get(&[key]), Some(&Value::Number(expected.into())));
    }
    assert_eq!(config.get(&["quoted"]), Some(&Value::String("12".into())));
    assert_eq!(config.get(&["truth"]), Some(&Value::Bool(true)));
    assert_eq!(config.get(&["nothing"]), Some(&Value::Null));
}

#[test]
fn rejects_ambiguous_or_unsupported_documents_with_diagnostics() {
    for (input, detail) in [
        ("outer:\n  x: 1\n  x: 2\n", "duplicate"),
        ("x: !custom value\n", "tag"),
        ("x: 1\n---\ny: 2\n", "document"),
        ("1: value\n", "string"),
        ("x: [\n", "yaml"),
    ] {
        let error = YamlAdapter.parse(input).unwrap_err().to_string();
        assert!(error.contains("YAML"), "{input:?}: {error}");
        assert!(
            error.contains("line") && error.contains("column"),
            "{input:?}: {error}"
        );
        assert!(error.to_lowercase().contains(detail), "{input:?}: {error}");
    }
}

#[test]
fn yaml_legacy_scalar_and_merge_semantics() {
    let config = YamlAdapter
        .parse(
            "defaults: &defaults {x: 1}\nmerged: {<<: *defaults, y: 2}\n\
             yes: yes\non: on\nleading: 017\nleading2: 0123\nunderscored: 1_000\n\
             inf: .inf\nnegative: -.inf\nnan: .nan\n",
        )
        .unwrap();
    assert_eq!(
        config.get(&["merged", "<<", "x"]),
        Some(&Value::Number("1".into()))
    );
    assert_eq!(config.get(&["merged", "x"]), None);
    for (key, value) in [
        ("yes", "yes"),
        ("on", "on"),
        ("leading", "017"),
        ("leading2", "0123"),
        ("underscored", "1_000"),
    ] {
        assert_eq!(config.get(&[key]), Some(&Value::String(value.into())));
    }
    for (key, value) in [("inf", "inf"), ("negative", "-inf"), ("nan", "NaN")] {
        assert_eq!(config.get(&[key]), Some(&Value::Number(value.into())));
    }
}

#[test]
fn yaml_recognized_tags() {
    let config = YamlAdapter
        .parse("string: !!str 123\ninteger: !!int '123'\nbinary: !!binary SGVsbG8=\n")
        .unwrap();
    assert_eq!(config.get(&["string"]), Some(&Value::String("123".into())));
    assert_eq!(config.get(&["integer"]), Some(&Value::Number("123".into())));
    assert_eq!(
        config.get(&["binary"]),
        Some(&Value::String("SGVsbG8=".into()))
    );
    let error = YamlAdapter
        .parse("x: !!timestamp 2024-01-02\n")
        .unwrap_err()
        .to_string();
    assert!(
        error.contains("YAML") && error.contains("line") && error.contains("column"),
        "{error}"
    );
    assert!(error.contains("tagged scalar"), "{error}");
}
