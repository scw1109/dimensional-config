#![cfg(feature = "yaml")]

use dimensional_config::core::{FormatAdapter, Value, YamlAdapter};

#[test]
fn scalar_forms_and_string_keys() {
    let config = YamlAdapter
        .parse("decimal: 12\nhex: 0x10\noctal: 0o17\nbinary: 0b101\nfloat: 1.5\nquoted: '12'\ntruth: true\nnothing: null\n")
        .unwrap();
    for (key, expected) in [
        ("decimal", "12"),
        ("hex", "16"),
        ("octal", "15"),
        ("binary", "5"),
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

// These spellings were strings in serde_yaml. Lowercase radix prefixes remain
// numeric, as checked by scalar_forms_and_string_keys.
#[test]
fn uppercase_radix_prefixes_remain_strings() {
    for spelling in ["0X10", "0XFF", "0O17", "0B101", "-0X10"] {
        let config = YamlAdapter.parse(&format!("v: {spelling}")).unwrap();
        assert_eq!(
            config.get(&["v"]),
            Some(&Value::String(spelling.into())),
            "{spelling}"
        );
    }
}

// The previous adapter returned overflowed implicit floats as strings and
// rejected explicitly tagged overflows; the replacement produces infinities.
#[test]
fn overflowing_float_behavior_change() {
    for (input, expected) in [
        ("1e999", "inf"),
        ("1e309", "inf"),
        ("-1e999", "-inf"),
        ("1.7976931348623159e308", "inf"),
        ("!!float 1e999", "inf"),
        ("!!float '1e999'", "inf"),
    ] {
        let config = YamlAdapter.parse(&format!("v: {input}")).unwrap();
        assert_eq!(
            config.get(&["v"]),
            Some(&Value::Number(expected.into())),
            "{input}"
        );
    }
}

#[test]
fn explicit_tag_behavior_changes() {
    // Previously these standard tags were ignored, even on mismatched kinds.
    for input in [
        "!!set",
        "!!set {a, b}",
        "!!omap [{a: 1}]",
        "!!pairs [{a: 1}]",
        "!!value x",
        "!!merge x",
        "!!map []",
        "!!seq {}",
    ] {
        let error = YamlAdapter
            .parse(&format!("v: {input}"))
            .unwrap_err()
            .to_string();
        assert!(error.contains("unsupported tag"), "{input}: {error}");
    }
    // The old adapter rejected the non-specific tag and empty !!null values.
    let config = YamlAdapter
        .parse("scalar: ! value\nsequence: ! [1]\nmapping: ! {a: 1}\nempty: !!null ''\nomitted: !!null\n")
        .unwrap();
    assert_eq!(
        config.get(&["scalar"]),
        Some(&Value::String("value".into()))
    );
    assert_eq!(
        config.get(&["sequence"]),
        Some(&Value::Array(vec![Value::Number("1".into())]))
    );
    assert_eq!(
        config.get(&["mapping", "a"]),
        Some(&Value::Number("1".into()))
    );
    assert_eq!(config.get(&["empty"]), Some(&Value::Null));
    assert_eq!(config.get(&["omitted"]), Some(&Value::Null));
}

#[test]
fn alias_as_implicit_mapping_key_behavior_change() {
    // The old parser accepted this alias as a mapping key.
    let error = YamlAdapter
        .parse("k: &k foo\n*k: 1\n")
        .unwrap_err()
        .to_string();
    assert!(
        error.contains("YAML") && error.contains("line 2"),
        "{error}"
    );
}

#[test]
fn internal_bom_compatibility_and_changes() {
    let config = YamlAdapter.parse("a: \u{feff}1").unwrap();
    assert_eq!(config.get(&["a"]), Some(&Value::String("\u{feff}1".into())));
    // Previously the trailing BOM was ignored, while the BOM-prefixed key
    // on the next line was an error.
    assert!(YamlAdapter.parse("a: 1\n\u{feff}\n").is_err());
    let config = YamlAdapter.parse("a: 1\n\u{feff}b: 2").unwrap();
    assert_eq!(config.get(&["\u{feff}b"]), Some(&Value::Number("2".into())));
}

#[test]
fn scalar_tags_on_collections_are_rejected() {
    // serde_yaml accepted these and returned the underlying collection.
    for input in [
        "!!str []",
        "!!str [1]",
        "!!str {a: 1}",
        "!!int [1]",
        "!!float [1]",
        "!!bool {}",
        "!!null [1]",
        "!!binary {}",
        "!<tag:yaml.org,2002:str> [1]",
    ] {
        let error = YamlAdapter
            .parse(&format!("v: {input}"))
            .unwrap_err()
            .to_string();
        assert!(error.contains("unsupported tag"), "{input}: {error}");
    }
}

#[test]
fn explicit_key_custom_tag_and_float_changes() {
    // The non-specific tag on a key was rejected by serde_yaml.
    let config = YamlAdapter.parse("! x: v").unwrap();
    assert_eq!(config.get(&["x"]), Some(&Value::String("v".into())));
    // serde_yaml accepted this directive-resolved custom tag as a string.
    let error = YamlAdapter
        .parse("%TAG !e! tag:example.com,2000:app/\n---\na: !e!foo x")
        .unwrap_err()
        .to_string();
    assert!(error.contains("unsupported tag"), "{error}");
    // serde_yaml parsed this tagged leading-zero number as Number("17").
    let error = YamlAdapter.parse("v: !!float 017").unwrap_err().to_string();
    assert!(error.contains("invalid floating point"), "{error}");
}

#[cfg(feature = "adapters-yaml")]
#[test]
fn hocon_yaml_adapter_remains_independent() {
    let input = "defaults: &defaults {x: 1}\nmerged: {<<: *defaults, y: 2}\n";
    let core = YamlAdapter.parse(input).unwrap();
    assert_eq!(
        core.get(&["merged", "<<", "x"]),
        Some(&Value::Number("1".into()))
    );
    let hocon = dimensional_config::hocon::adapters::yaml::parse(input, None).unwrap();
    assert_eq!(hocon.get_i64("merged.x").unwrap(), 1);
}
