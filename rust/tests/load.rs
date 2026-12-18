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
fn unresolved_no_dimension_and_base_are_preserved() {
    let options = hocon::ParseOptions::defaults().with_resolve_substitutions(false);
    let plain = hocon::parse_string_with_options("a = ${missing}", options.clone()).unwrap();
    let config = DimensionalConfig::from_config(plain.clone()).unwrap();
    assert_eq!(config.base, plain);
    assert!(!config.base.is_resolved());
    let dimensional =
        hocon::parse_string_with_options("dimensions {} \na = ${missing}", options).unwrap();
    let dimensional = DimensionalConfig::from_config(dimensional).unwrap();
    assert!(!dimensional.base.is_resolved());
    assert!(!dimensional.base.has("dimensions"));
    assert!(dimensional
        .base
        .resolve(hocon::ResolveOptions::defaults())
        .is_err());
}

#[test]
fn unresolved_leaf_relocation_and_base_resolution_preserve_history() {
    let config = DimensionalConfig::from_string_unresolved(
        r#"
        dimensions { dimension-keys=[env], available-dimensions { env=[dev] } }
        source=world
        greeting="hello" ${source}
        n=1
        n=${n}2
        "dimension:env=dev" { msg="selected" ${source}, nested { x=${source} } }
    "#,
    )
    .unwrap();
    assert!(!config.base.is_resolved());
    assert_eq!(config.items.len(), 2);
    assert!(!config.base.has(r#""dimension:env=dev""#));
    let resolved = config
        .base
        .resolve(hocon::ResolveOptions::defaults())
        .unwrap();
    assert_eq!(resolved.get_string("greeting").unwrap(), "hello world");
    assert_eq!(resolved.get_string("n").unwrap(), "12");
    let source = vec!["dimension:env=dev".into(), "msg".into()];
    let destination = vec!["selected".into(), "msg".into()];
    let moved = config
        .original
        .copy_segments_to(&source, &config.base, &destination)
        .unwrap();
    assert_eq!(
        moved
            .resolve(hocon::ResolveOptions::defaults())
            .unwrap()
            .get_string("selected.msg")
            .unwrap(),
        "selected world"
    );
    assert!(config.original.has(r#""dimension:env=dev".msg"#));
    assert!(!config.original.is_resolved());
}

#[test]
fn removing_only_unresolved_dimension_restores_resolved_base() {
    let config = DimensionalConfig::from_string_unresolved(
        r#"
      dimensions { dimension-keys=[env], available-dimensions { env=[dev] } }
      source=world
      "dimension:env=dev" { x=${source} }
    "#,
    )
    .unwrap();
    assert!(!config.original.is_resolved());
    assert!(config.base.is_resolved());
    assert_eq!(config.items.len(), 1);
    assert_eq!(config.base.get_string("source").unwrap(), "world");
    assert!(!config.base.has(r#""dimension:env=dev""#));
}

#[test]
fn unresolved_file_load_preserves_relative_includes() {
    let config =
        DimensionalConfig::from_file_unresolved(fixture("project1/project1.conf")).unwrap();
    assert_eq!(config.dimensions.dimension_keys, ["environment", "network"]);
    assert_eq!(config.items.len(), 5);
    assert!(!config.base.get_bool("app1.enable").unwrap());
    assert!(!config.base.get_bool("app2.enable").unwrap());
    assert_eq!(config.base.keys(), ["app1", "app2"]);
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
