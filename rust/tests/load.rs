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
    assert_eq!(config.base.keys(), ["debug", "production", "key-k1"]);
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
    assert_eq!(config.dimensions.dimension_keys, ["env"]);
    assert_eq!(config.dimensions.available_dimensions["env"], ["dev"]);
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
fn rank_sort_is_not_input_order() {
    let config = DimensionalConfig::from_string(r#"
      dimensions { dimension-keys = [env, network], available-dimensions { env = [dev], network = [local] } }
      "dimension:env=dev" { x = 1 }
      "dimension:network=local" { x = 2 }
    "#).unwrap();
    assert_eq!(
        config
            .items
            .iter()
            .map(|i| (i.item.pattern(), i.item.rank()))
            .collect::<Vec<_>>(),
        [("network=local", 4), ("env=dev", 5)]
    );
    assert!(config.base.keys().is_empty());
}

#[test]
fn null_leaves_are_not_discovered() {
    let config = DimensionalConfig::from_string(
        r#"
      dimensions { dimension-keys = [env], available-dimensions { env = [dev, prod] } }
      "dimension:env=dev" { hidden = null }
      "dimension:env=prod" { hidden = null, visible = 1 }
    "#,
    )
    .unwrap();
    assert_eq!(config.items.len(), 1);
    assert_eq!(config.items[0].path.last().unwrap(), "visible");
    assert!(config
        .base
        .get(r#""dimension:env=dev".hidden"#)
        .unwrap()
        .is_null());
    assert!(!config.base.has(r#""dimension:env=prod""#));
}

#[test]
fn java_path_probe_cases() {
    let def = "dimensions { dimension-keys=[env], available-dimensions { env=[dev] } }\n";
    for (name, body, expected) in [
        (
            "incidental",
            r#""prefix-dimension:env=dev" { x=1 }"#,
            "env=dev",
        ),
        (
            "nested-dim",
            r#""dimension:env=dev" { "dimension:env=dev" { x=1 } }"#,
            "env=dev",
        ),
    ] {
        let config = DimensionalConfig::from_string(&format!("{def}{body}")).unwrap();
        assert_eq!(config.items.len(), 1, "{name}");
        assert_eq!(config.items[0].item.pattern(), expected, "{name}");
        assert!(config.base.keys().is_empty(), "{name}");
        println!("{name} pattern={expected:?} base=empty");
    }
    assert!(DimensionalConfig::from_string(&format!(
        r#"{def}"dimension:env=dev\"suffix" {{ x=1 }}"#
    ))
    .is_err());
}

#[test]
fn project1_includes_merge_blocks_and_strip_all() {
    let config = DimensionalConfig::from_file(fixture("project1/project1.conf")).unwrap();
    assert_eq!(config.dimensions.dimension_keys, ["environment", "network"]);
    let production: Vec<_> = config
        .items
        .iter()
        .filter(|i| i.item.pattern() == "environment=production")
        .collect();
    assert_eq!(production.len(), 2);
    assert!(production.iter().any(|i| i.path[1] == "app1"));
    assert!(production.iter().any(|i| i.path[1] == "app2"));
    assert_eq!(config.base.keys(), ["app1", "app2"]);
    assert!(!config.base.get_bool("app1.enable").unwrap());
    assert!(!config.base.get_bool("app2.enable").unwrap());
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
