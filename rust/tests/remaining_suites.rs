use dimensional_config::DimensionalConfig;
use std::path::PathBuf;

fn java_fixture(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../legacy/src/test/resources")
        .join(name)
}

fn parameter_fixture(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name)
}

#[test]
fn file_include_java_cases() {
    let dc = DimensionalConfig::from_file(java_fixture("project1/project1.conf")).unwrap();
    for (environment, network, enabled, debug) in [
        (Some("production"), Some("internal"), true, true),
        (Some("production"), Some("external"), true, false),
        (None, None, false, false),
    ] {
        let mut selector = dc.selector();
        if let Some(value) = environment {
            selector.set("environment", value);
        }
        if let Some(value) = network {
            selector.set("network", value);
        }
        let config = selector.get_config().unwrap();
        assert_eq!(config.get_bool("app1.enable").unwrap(), enabled);
        assert_eq!(config.get_bool("app2.enable").unwrap(), enabled);
        assert_eq!(config.has("app1.debug"), debug);
        assert_eq!(config.has("debug-settings"), debug);
        if debug {
            assert!(config.get_bool("app1.debug").unwrap());
            assert_eq!(config.get_i64("debug-settings.a").unwrap(), 1);
            assert_eq!(config.get_i64("debug-settings.b").unwrap(), 2);
        }
    }
}

#[test]
fn unmerged_parameter_resolve_java_cases() {
    let dc = DimensionalConfig::from_file_unresolved(parameter_fixture("parameter-resolve.conf"))
        .unwrap();
    assert!(!dc.original.is_resolved());
    let config = dc.selector().get_config().unwrap();
    assert_eq!(config.get_string("resolved-value").unwrap(), "base-value");
    let config = dc
        .selector()
        .set("environment", "stage")
        .get_config()
        .unwrap();
    assert_eq!(config.get_string("source-value").unwrap(), "base-value");
    assert_eq!(config.get_string("resolved-value").unwrap(), "base-value");

    let missing = DimensionalConfig::from_file_unresolved(parameter_fixture(
        "parameter-resolve-missing.conf",
    ))
    .unwrap();
    assert!(!missing.original.is_resolved());
    assert!(missing.selector().get_config().is_err());
}

#[test]
fn issue_10_selected_dimension_substitutions_resolve_after_merge() {
    let dc = DimensionalConfig::from_file_unresolved(parameter_fixture("parameter-resolve.conf"))
        .unwrap();
    let config = dc
        .selector()
        .set("environment", "production")
        .get_config()
        .unwrap();
    assert_eq!(
        config.get_string("dimension-reference").unwrap(),
        "base-reference"
    );
    assert_eq!(
        config.get_string("source-value").unwrap(),
        "production-value"
    );
    assert_eq!(
        config.get_string("resolved-value").unwrap(),
        "production-value"
    );
}

#[test]
fn real_case_servant_java_cases() {
    let dc = DimensionalConfig::from_file(java_fixture("servant/application.conf")).unwrap();
    for (environment, port, count, id) in [
        ("production", 6666, 4, "servant-line"),
        ("development", 7777, 2, "servant-slack-rtm"),
    ] {
        let config = dc
            .selector()
            .set("environment", environment)
            .get_config()
            .unwrap();
        assert_eq!(config.get_i64("servant.server.port").unwrap(), port);
        let connectors = config.get_list("servant.connectors").unwrap();
        assert_eq!(connectors.len(), count);
        assert_eq!(connectors[1].as_object().unwrap()["id"].as_str(), Some(id));
    }
}
