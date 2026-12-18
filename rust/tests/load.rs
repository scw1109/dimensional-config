use dimensional_config::DimensionalConfig;
use std::path::PathBuf;

fn fixture(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../src/test/resources")
        .join(name)
}

#[test]
fn simple_fixture_loads_and_strips_ranked_leaves() {
    let config = DimensionalConfig::from_file(fixture("simple-dimensional-config.conf")).unwrap();
    assert_eq!(
        config.dimensions.dimension_keys,
        ["environment", "cluster", "network"]
    );
    assert_eq!(
        config.dimensions.available_dimensions["cluster"],
        ["west", "east"]
    );
    assert!(config.items.len() > 9);
    assert!(config
        .items
        .windows(2)
        .all(|w| w[0].item.rank() <= w[1].item.rank()));
    assert!(config
        .items
        .iter()
        .any(|i| i.item.pattern() == "network=internal;environment=stage"
            && i.path.last().unwrap() == "key-k1"
            && i.value.as_str() == Some("internal-stage")));
    assert!(config.base.get_bool("debug").unwrap());
    assert_eq!(config.base.get_string("key-k1").unwrap(), "default");
    assert!(!config.base.has("dimensions"));
    assert!(!config.base.has(r#""dimension:cluster=east""#));
}

#[test]
fn no_dimension_fixture_passes_through() {
    let config = DimensionalConfig::from_file(fixture("no-dimension-config.conf")).unwrap();
    assert!(!config.dimension_available);
    assert_eq!(config.base, config.original);
    assert!(config.items.is_empty());
}

#[test]
fn quoted_nested_segments_and_empty_objects() {
    let config = DimensionalConfig::from_string(
        r#"
        dimensions { dimension-keys = [env], available-dimensions { env = [dev] } }
        "literal.parent" {
          keep = 42
          "dimension:env=dev" { "leaf.with.dot" = yes }
          "dimension:env=unknown" {}
        }
    "#,
    )
    .unwrap();
    assert_eq!(config.items.len(), 1);
    assert_eq!(
        config.items[0].path,
        ["literal.parent", "dimension:env=dev", "leaf.with.dot"]
    );
    assert_eq!(config.base.get_i64(r#""literal.parent".keep"#).unwrap(), 42);
    assert!(config
        .base
        .has(r#""literal.parent"."dimension:env=unknown""#));
    assert!(!config.base.has(r#""literal.parent"."dimension:env=dev""#));
}

#[test]
fn unresolved_no_dimension_is_preserved_but_dimensional_is_rejected() {
    let options = hocon::ParseOptions::defaults().with_resolve_substitutions(false);
    let plain = hocon::parse_string_with_options("a = ${missing}", options.clone()).unwrap();
    let config = DimensionalConfig::from_config(plain.clone()).unwrap();
    assert_eq!(config.base, plain);
    assert!(!config.base.is_resolved());
    let dimensional =
        hocon::parse_string_with_options("dimensions {} \na = ${missing}", options).unwrap();
    assert!(DimensionalConfig::from_config(dimensional).is_err());
}

#[test]
fn servant_nested_blocks_and_includes() {
    let config = DimensionalConfig::from_file(fixture("servant/application.conf")).unwrap();
    assert!(config.items.iter().any(|i| i
        .path
        .starts_with(&["servant".into(), "dimension:environment=development".into()])));
    assert!(!config
        .base
        .has(r#"servant."dimension:environment=development""#));
    assert!(config.base.has("servant"));
}
