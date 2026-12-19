use dimensional_config::core::deferred::{DeferredConfig, Expression};
use std::collections::HashMap;

#[test]
fn selection_precedes_resolution_on_owned_tree() {
    let config = DeferredConfig::parse(
        r#"
        dimensions { dimension-keys=[env], available-dimensions { env=[dev] } }
        "dimension:env=dev" { answer=42 }
        result=${answer}
        "#,
    )
    .unwrap();
    assert!(config.resolve().is_err());
    let selected = config
        .select(&HashMap::from([("env".into(), "dev".into())]))
        .unwrap();
    assert_eq!(
        selected.resolve().unwrap().get_i64(&["result"]).unwrap(),
        42
    );
}

#[test]
fn roundtrip_retains_self_reference_history_and_concatenation() {
    let config = DeferredConfig::parse(
        r#"
        source=world
        n=1
        n=${n}2
        greeting="hello" ${source}
        "#,
    )
    .unwrap();
    assert!(config.root.prior_values.iter().any(|(key, _)| key == "n"));
    assert!(config
        .root
        .fields
        .iter()
        .any(|(key, value)| key == "n" && matches!(value, Expression::Concat { .. })));
    let resolved = config.resolve().unwrap();
    assert_eq!(resolved.get_string(&["n"]).unwrap(), "12");
    assert_eq!(resolved.get_string(&["greeting"]).unwrap(), "hello world");
}

#[test]
fn selected_leaf_preserves_prior_history() {
    let config = DeferredConfig::parse(
        r#"
        dimensions { dimension-keys=[env], available-dimensions { env=[dev] } }
        "dimension:env=dev" { n=1, n=${n}2 }
        "#,
    )
    .unwrap();
    let selected = config
        .select(&HashMap::from([("env".into(), "dev".into())]))
        .unwrap();
    assert_eq!(
        selected.resolve().unwrap().get_string(&["n"]).unwrap(),
        "12"
    );
}

#[test]
fn selection_matches_legacy_for_nested_references_and_optional_values() {
    let input = r#"
        dimensions { dimension-keys=[env], available-dimensions { env=[dev] } }
        app { source=base, keep=42, result=${app.source} }
        "dimension:env=dev" { app { source=selected, value=${app.keep} } }
        optional=${?Q8_UNLIKELY_TEST_ENVIRONMENT_VARIABLE}
    "#;
    let selection = HashMap::from([("env".into(), "dev".into())]);
    let core = DeferredConfig::parse(input)
        .unwrap()
        .select(&selection)
        .unwrap()
        .resolve()
        .unwrap();
    let legacy = dimensional_config::DimensionalConfig::from_string_unresolved(input).unwrap();
    let legacy = legacy.selector().set("env", "dev").get_config().unwrap();
    for key in ["source", "result", "value", "keep"] {
        assert_eq!(
            core.get_string(&["app", key]).unwrap(),
            legacy.get_string(&format!("app.{key}")).unwrap(),
            "{key}"
        );
    }
}

#[test]
fn owned_tree_resolution_fails_for_missing_required_substitution() {
    let config = DeferredConfig::parse("a=${Q8_unlikely_missing_value}").unwrap();
    assert!(config.resolve().is_err());
}

#[test]
fn placeholder_free_parse_retains_reset_markers() {
    let config = DeferredConfig::parse("x=[1]").unwrap();
    assert!(config.root.reset_keys.contains("x"));
}

#[test]
fn fallback_append_behavior_matches_legacy() {
    let input = r#"
        dimensions { dimension-keys=[env], available-dimensions { env=[dev] } }
        x += base
        "dimension:env=dev" { x += selected }
    "#;
    let selected = DeferredConfig::parse(input)
        .unwrap()
        .select(&HashMap::from([("env".into(), "dev".into())]))
        .unwrap()
        .resolve()
        .unwrap();
    let legacy = dimensional_config::DimensionalConfig::from_string_unresolved(input).unwrap();
    let legacy = legacy.selector().set("env", "dev").get_config().unwrap();
    let core_values = match selected.get(&["x"]).unwrap() {
        dimensional_config::core::Value::Array(values) => values.clone(),
        other => panic!("expected array, got {other:?}"),
    };
    let legacy_values = legacy
        .get_list("x")
        .unwrap()
        .iter()
        .map(|value| dimensional_config::core::Value::String(value.as_str().unwrap().to_owned()))
        .collect::<Vec<_>>();
    assert_eq!(core_values, legacy_values);
}

#[test]
fn core_resolver_matches_adapter_for_selected_references_and_history() {
    let input = r#"
        dimensions { dimension-keys=[env], available-dimensions { env=[dev] } }
        source=world
        n=1
        n=${n}2
        greeting="hello" ${source}
        result=${selected}
        "dimension:env=dev" { selected=${source} }
        "#;
    let selected = DeferredConfig::parse(input)
        .unwrap()
        .select(&HashMap::from([("env".into(), "dev".into())]))
        .unwrap();
    let core = selected.resolve_core().unwrap();
    let adapter = selected.resolve().unwrap();
    for key in ["source", "n", "greeting", "result", "selected"] {
        assert_eq!(core.get(&[key]), adapter.get(&[key]), "{key}");
    }
}

#[test]
fn core_resolver_reports_missing_and_cycles_and_omits_optional() {
    let optional = DeferredConfig::parse("x=${?Q8_UNLIKELY_TEST_ENVIRONMENT_VARIABLE}").unwrap();
    assert!(optional.resolve_core().unwrap().get(&["x"]).is_none());
    for input in ["a=${Q8_unlikely_missing_value}", "a=${b}\nb=${a}"] {
        assert!(
            DeferredConfig::parse(input)
                .unwrap()
                .resolve_core()
                .is_err(),
            "{input}"
        );
    }
}

#[test]
fn core_resolver_append_and_reset_match_adapter() {
    let config = DeferredConfig::parse("items=[old]\nitems=[fresh]\nitems += extra").unwrap();
    let core = config.resolve_core().unwrap();
    let adapter = config.resolve().unwrap();
    assert_eq!(core.get(&["items"]), adapter.get(&["items"]));
}

#[test]
fn core_resolver_numeric_object_array_concat_matches_adapter() {
    let config = DeferredConfig::parse("x=[a] { 2=c, 0=b, ignored=d }").unwrap();
    assert_eq!(
        config.resolve_core().unwrap().get(&["x"]),
        config.resolve().unwrap().get(&["x"])
    );
}

#[test]
fn core_resolver_does_not_yet_handle_optional_environment_lists() {
    let config = DeferredConfig::parse("x=${?Q8_UNLIKELY_ENV_LIST[]}").unwrap();
    assert!(config.resolve().is_ok());
    assert!(config.resolve_core().is_err());
}
