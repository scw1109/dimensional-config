use dimensional_config::DimensionalConfig;
use std::path::PathBuf;

fn fixture(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../legacy/src/test/resources")
        .join(name)
}

#[test]
fn simple_java_selection_cases() {
    let dc = DimensionalConfig::from_file(fixture("simple-dimensional-config.conf")).unwrap();
    let cases = [
        (
            Some("production"),
            Some("west"),
            Some("external"),
            false,
            true,
            "external-production",
        ),
        (
            Some("production"),
            Some("east"),
            Some("internal"),
            true,
            true,
            "internal-production",
        ),
        (
            Some("stage"),
            Some("east"),
            Some("internal"),
            true,
            false,
            "internal-stage",
        ),
        (
            Some("production"),
            Some("west"),
            None,
            true,
            true,
            "production",
        ),
        (Some("stage"), Some("west"), None, true, false, "stage"),
        (None, Some("west"), Some("external"), false, false, "west"),
        (Some("production"), None, None, true, true, "production"),
        (None, Some("east"), None, true, false, "east"),
        (None, None, Some("external"), false, false, "external"),
        (None, None, None, true, false, "default"),
    ];
    for (env, cluster, network, debug, production, k1) in cases {
        let mut selector = dc.selector();
        for (key, value) in [
            ("environment", env),
            ("cluster", cluster),
            ("network", network),
        ] {
            if let Some(value) = value {
                selector.set(key, value);
            }
        }
        let config = selector.get_config().unwrap();
        assert_eq!(config.get_bool("debug").unwrap(), debug);
        assert_eq!(config.get_bool("production").unwrap(), production);
        assert_eq!(config.get_string("key-k1").unwrap(), k1);
        for (key, value) in [
            ("key-environment", env),
            ("key-cluster", cluster),
            ("key-network", network),
        ] {
            if let Some(value) = value {
                assert_eq!(config.get_string(key).unwrap(), value);
            }
        }
        if env == Some("stage") {
            assert_eq!(config.get_string("testing.a").unwrap(), "1");
            assert_eq!(
                config.get_string("testing.b").unwrap(),
                if network.is_some() { "4" } else { "2" }
            );
            if network.is_some() {
                assert_eq!(config.get_string("testing.c").unwrap(), "3");
            } else {
                assert!(!config.has("testing.c"));
            }
        }
    }
}

#[test]
fn no_dimension_java_case_and_unresolved_passthrough() {
    let dc = DimensionalConfig::from_file(fixture("no-dimension-config.conf")).unwrap();
    let config = dc
        .selector()
        .set("environment", "production")
        .get_config()
        .unwrap();
    for (key, value) in [("key1", "1"), ("app.key1", "1"), ("app.key2", "2")] {
        assert_eq!(config.get_string(key).unwrap(), value);
    }
    let dc = DimensionalConfig::from_string_unresolved("x=${missing}").unwrap();
    assert_eq!(dc.selector().get_config().unwrap(), dc.original);
    assert!(!dc.selector().get_config().unwrap().is_resolved());
}

#[test]
fn unresolved_selected_and_base_values_resolve_after_merge() {
    let dc = DimensionalConfig::from_string_unresolved(
        r#"
      dimensions { dimension-keys = [env], available-dimensions { env = [dev] } }
      base = hello
      selected = default
      result = ${selected}
      "dimension:env=dev" { selected = ${base} }
    "#,
    )
    .unwrap();
    let config = dc.selector().set("env", "dev").get_config().unwrap();
    assert_eq!(config.get_string("selected").unwrap(), "hello");
    assert_eq!(config.get_string("result").unwrap(), "hello");
    let missing = DimensionalConfig::from_string_unresolved(
        r#"
      dimensions { dimension-keys = [env], available-dimensions { env = [dev] } }
      x = ${missing}
    "#,
    )
    .unwrap();
    assert!(missing.selector().get_config().is_err());
}

#[test]
fn rank_nested_fallback_and_repeated_set() {
    let dc = DimensionalConfig::from_string_unresolved(r#"
      dimensions { dimension-keys = [env, net], available-dimensions { env = [dev, prod], net = [local] } }
      app { keep = base, x = base }
      "dimension:env=dev" { app.x = env }
      "dimension:net=local" { app.x = net, app.other = yes }
    "#).unwrap();
    let mut selector = dc.selector();
    selector
        .set("env", "prod")
        .set("env", "dev")
        .set("net", "local")
        .set("unknown", "ignored");
    let result = selector.get_config().unwrap();
    assert_eq!(result.get_string("app.x").unwrap(), "env");
    assert_eq!(result.get_string("app.other").unwrap(), "yes");
    assert_eq!(result.get_string("app.keep").unwrap(), "base");
    selector.set("env", "unknown");
    assert_eq!(
        selector.get_config().unwrap().get_string("app.x").unwrap(),
        "net"
    );
}
