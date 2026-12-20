#![cfg(feature = "adapters")]

use dimensional_config::hocon::adapters::{env, json5, properties, toml, yaml};
use std::collections::HashMap;

#[test]
fn environment_mapping_reports_collisions_and_bad_lines() {
    let options = || env::Options {
        prefix: "APP_".into(),
        origin: None,
    };
    let vars = HashMap::from([
        ("APP_DB__HOST".into(), "db.example".into()),
        ("APP_OTHER".into(), "value".into()),
    ]);
    let config = env::load_from(&vars, options()).unwrap();
    assert_eq!(config.get_string("db.host").unwrap(), "db.example");
    let collision = HashMap::from([
        ("APP_A__B".into(), "one".into()),
        ("APP_a__b".into(), "two".into()),
    ]);
    assert!(env::load_from(&collision, options()).is_err());
    assert!(env::load(env::Options::default()).is_err());
    assert!(env::parse_dotenv("APP_A='unterminated", options()).is_err());
    let config = env::parse_dotenv("APP_A=one\nAPP_A=two\n", options()).unwrap();
    assert_eq!(config.get_string("a").unwrap(), "two");
}

#[test]
fn json5_scanner_and_errors() {
    let config = json5::parse(
        "{ unquoted: 'hello', hex: 0x10, nested: {ok: true}, list: [1, 2,], }",
        Some("fixture"),
    )
    .unwrap();
    assert_eq!(config.get_string("unquoted").unwrap(), "hello");
    assert_eq!(config.get_i64("hex").unwrap(), 16);
    for input in [
        "{x: NaN}",
        "{x: Infinity}",
        "{x: 'unterminated}",
        "[1]",
        "{x: 1} trailing",
    ] {
        assert!(json5::parse(input, Some("fixture")).is_err(), "{input}");
    }
}

#[test]
fn other_adapters_parse_values_and_reject_invalid_input() {
    let config = properties::parse("a.b=value\n", None).unwrap();
    assert_eq!(config.get_string("a.b").unwrap(), "value");
    assert!(properties::parse("x=\\uZZZZ", None).is_err());

    let config = toml::parse("x = 42\nflag = true\nitems = [1, 2]\n", None).unwrap();
    assert_eq!(config.get_i64("x").unwrap(), 42);
    assert!(toml::parse("x = [", None).is_err());
    assert!(toml::parse("x = inf", None).is_err());

    let config = yaml::parse("x: 42\nflag: true\nitems: [1, 2]\n", None).unwrap();
    assert_eq!(config.get_i64("x").unwrap(), 42);
    assert!(yaml::parse("x: [", None).is_err());
    assert!(yaml::parse("x: 1\n---\ny: 2", None).is_err());
    assert!(yaml::parse("- root\n- array", None).is_err());
}
