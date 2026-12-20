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
