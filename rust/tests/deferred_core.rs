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
fn core_resolver_optional_environment_lists_match_adapter_when_missing() {
    let config = DeferredConfig::parse("x=${?Q8_UNLIKELY_ENV_LIST[]}").unwrap();
    assert_eq!(config.resolve().unwrap(), config.resolve_core().unwrap());
}

#[test]
fn core_resolver_environment_list_is_indexed_and_stops_at_gap() {
    let config = DeferredConfig::parse("x=${Q8_LIST[]}\ny=${?MISSING[]}").unwrap();
    let env = HashMap::from([
        ("Q8_LIST".into(), "ignored".into()),
        ("Q8_LIST_0".into(), "".into()),
        ("Q8_LIST_1".into(), "one".into()),
        ("Q8_LIST_3".into(), "ignored".into()),
    ]);
    let result = config.resolve_core_with_env(&env).unwrap();
    assert_eq!(
        result.get(&["x"]),
        Some(&dimensional_config::core::Value::Array(vec![
            dimensional_config::core::Value::String("".into()),
            dimensional_config::core::Value::String("one".into()),
        ]))
    );
    assert!(result.get(&["y"]).is_none());
    assert!(DeferredConfig::parse("x=${Q8_LIST[]}")
        .unwrap()
        .resolve_core_with_env(&HashMap::from([(
            "Q8_LIST".into(),
            "scalar is not a list".into()
        ),]))
        .is_err());
}

#[test]
fn history_and_fallback_cases_match_adapter() {
    let cases = [
        ("x=base\nx=${x}suffix", "x"),
        ("x=[a]\nx += b\nx += c", "x"),
        ("x=[a]\nx=[b]\nx += c", "x"),
        ("x={a=1}\nx=${x} {b=2}", "x"),
        ("x=${?x}foo", "x"),
    ];
    for (source, key) in cases {
        let config = DeferredConfig::parse(source).unwrap();
        assert_eq!(
            config
                .resolve_core_with_env(&HashMap::new())
                .unwrap()
                .get(&[key]),
            config.resolve().unwrap().get(&[key]),
            "{source}"
        );
    }
}

#[test]
fn nested_self_reference_chains_match_adapter() {
    let array = DeferredConfig::parse("x=[a]\nx=[${x},b]\nx=[${x},c]").unwrap();
    assert_eq!(
        array.resolve().unwrap(),
        array.resolve_core_with_env(&HashMap::new()).unwrap()
    );
    let object = DeferredConfig::parse("x={a=1}\nx={history=${x}}\nx={history=${x}}").unwrap();
    assert_eq!(
        object.resolve().unwrap(),
        object.resolve_core_with_env(&HashMap::new()).unwrap()
    );
}

#[test]
fn selected_history_matches_legacy_cases() {
    let cases = [
        ("x=[base]", "x += selected"),
        ("x += base", "x += selected"),
        ("x=[old]\nx=[base]", "x += selected"),
        ("x=base", "x=${?x}selected"),
        ("x={a=1}", "x=${?x} {b=2}"),
    ];
    for (base, selected) in cases {
        let source = format!(
            "dimensions {{ dimension-keys=[env], available-dimensions {{ env=[dev] }} }}\n{base}\n\"dimension:env=dev\" {{ {selected} }}"
        );
        let core = DeferredConfig::parse(&source)
            .unwrap()
            .select(&HashMap::from([("env".into(), "dev".into())]))
            .unwrap();
        let legacy =
            dimensional_config::DimensionalConfig::from_string_unresolved(&source).unwrap();
        let legacy = legacy.selector().set("env", "dev").get_config();
        let core = core.resolve_core_with_env(&HashMap::new());
        match (core, legacy) {
            (Ok(core), Ok(legacy)) => {
                assert_eq!(core.get(&["x"]), legacy.get("x").as_ref(), "{source}");
            }
            (Err(_), Err(_)) => {}
            (core, legacy) => panic!("different success for {source}: {core:?} vs {legacy:?}"),
        }
    }
}

#[test]
fn prefix_self_reference_uses_prior_object() {
    let config = DeferredConfig::parse("x={a=1}\nx=${x.a}").unwrap();
    assert_eq!(
        config.resolve().unwrap(),
        config.resolve_core_with_env(&HashMap::new()).unwrap()
    );
}

#[test]
fn deferred_core_selects_java_fixture_for_all_standard_cases() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../legacy/src/test/resources/simple-dimensional-config.conf");
    let core = DeferredConfig::parse_file(&path).unwrap();
    let legacy = dimensional_config::DimensionalConfig::from_file_unresolved(&path).unwrap();
    for (environment, network) in [("stage", "internal"), ("production", "external")] {
        let values = HashMap::from([
            ("environment".into(), environment.into()),
            ("network".into(), network.into()),
            ("cluster".into(), "east".into()),
        ]);
        let result = core.select(&values).unwrap().resolve_core().unwrap();
        let legacy_result = legacy
            .selector()
            .set("environment", environment)
            .set("network", network)
            .set("cluster", "east")
            .get_config()
            .unwrap();
        for key in ["debug", "production", "key-k1"] {
            assert_eq!(
                result.get(&[key]),
                legacy_result.get(key).as_ref(),
                "{environment} {network} {key}"
            );
        }
    }
}

#[test]
fn mandatory_reference_to_absent_optional_matches_adapter() {
    let config = DeferredConfig::parse("a=${?Q8_UNLIKELY_VALUE}\nx=${a}").unwrap();
    assert_eq!(
        config.resolve().unwrap(),
        config.resolve_core_with_env(&HashMap::new()).unwrap()
    );
}

#[test]
fn differential_additional_reference_cases() {
    let cases = [
        "a=1\nb=${a}",
        "a={b=1}\nc=${a.b}",
        "a=${?Q8_UNLIKELY_VALUE} suffix",
        "a=${?Q8_UNLIKELY_VALUE}${?Q8_UNLIKELY_VALUE}",
        "a={b=1}\na={c=${a.b}}",
        "a={b=1}\na={b=${a.b}2}",
        "a={b=1}\na=${a} {c=2}\na=${a} {d=3}",
        "a=[one]\na=[${a},two]",
        "a=${?b}\nb=${?a}",
        "a=${?a}foo\nb=${a}",
        "a=${?a}foo\nb=${a}\na=${?a}bar",
        "a={b=1}\na=${?a.missing}",
        "a={b=1}\na=${a.b}",
        "a={b=1}\na=${a} {c=${a.b}}",
        "a={b=1}\na={b=2}\na=${a}",
        "a={x=one}\na.x=${a.x}two\na={x=three}",
        "a={x=one}\na.x=${a.x}two\na={y=three}",
        "a={x=one}\na.x=${a.x}two\na=${a}",
        "a={x=one}\na.x=${a.x}two\na={x=three,prev=${a}}",
        "a={x=one}\na.x=${a.x}two\na={y=three}\na={z=four}",
        "a={x=base}\na=${a} {x=new,y=${a.x}}",
        "a={x=base}\na=${a} {x=new,y=${?a.x}}",
    ];
    for source in cases {
        let config = DeferredConfig::parse(source).unwrap();
        let expected = config.resolve();
        let actual = config.resolve_core_with_env(&HashMap::new());
        match (expected, actual) {
            (Ok(expected), Ok(actual)) => assert_eq!(expected, actual, "{source}"),
            (Err(_), Err(_)) => {}
            (expected, actual) => panic!("{source}: adapter={expected:?}, core={actual:?}"),
        }
    }
}

#[test]
fn owned_assignment_builder_preserves_history_and_nested_fields() {
    use dimensional_config::core::deferred::Expression;
    let mut config = DeferredConfig::parse("a { x=one }").unwrap();
    let fragment = DeferredConfig::parse("a.x=${a.x}two").unwrap();
    let Expression::Object(inner) = &fragment.root.fields[0].1 else {
        panic!("object expected")
    };
    config
        .assign(&["a".into(), "x".into()], inner.fields[0].1.clone())
        .unwrap();
    let expected = DeferredConfig::parse("a { x=one }\na.x=${a.x}two").unwrap();
    assert_eq!(
        config.resolve_core_with_env(&HashMap::new()).unwrap(),
        expected.resolve().unwrap()
    );
}

#[test]
fn owned_assignment_builder_matches_parser_for_nested_rewrites() {
    use dimensional_config::core::deferred::Expression;
    let cases = [
        ("a {x=one}", "a.x=${a.x}two", "a.x=three"),
        ("a {x=one}", "a.x=${a.x}two", "a=${a}"),
    ];
    for (first, second, third) in cases {
        let mut config = DeferredConfig::parse(first).unwrap();
        let fragment = DeferredConfig::parse(second).unwrap();
        let Expression::Object(inner) = &fragment.root.fields[0].1 else {
            panic!("object expected")
        };
        config
            .assign(&["a".into(), "x".into()], inner.fields[0].1.clone())
            .unwrap();
        let fragment = DeferredConfig::parse(third).unwrap();
        let (path, value) = match &fragment.root.fields[0].1 {
            Expression::Object(inner) => (vec!["a".into(), "x".into()], inner.fields[0].1.clone()),
            value => (vec!["a".into()], value.clone()),
        };
        config.assign(&path, value).unwrap();
        let expected = DeferredConfig::parse(&format!("{first}\n{second}\n{third}")).unwrap();
        assert_eq!(
            config.resolve_core_with_env(&HashMap::new()).unwrap(),
            expected.resolve().unwrap(),
            "{first}; {second}; {third}"
        );
    }
}

#[test]
fn failed_owned_assignment_is_transactional() {
    use dimensional_config::core::deferred::Expression;
    let mut config = DeferredConfig::parse("a=one").unwrap();
    let before = config.clone();
    assert!(config
        .assign(
            &[],
            Expression::Value(dimensional_config::core::Value::Null)
        )
        .is_err());
    assert_eq!(config, before);
}

#[test]
fn owned_hocon_builder_matches_selected_assignment_cases() {
    let cases = [
        "a=1\na=${a}2",
        "a={x=one}\na.x=${a.x}two\na=${a}",
        "items=[old]\nitems=[reset]\nitems += next",
        "dimensions { dimension-keys=[env], available-dimensions { env=[dev] } }\n\"dimension:env=dev\" { answer=42 }\nresult=${answer}",
    ];
    for source in cases {
        let core = DeferredConfig::parse_owned(source).unwrap();
        let adapter = DeferredConfig::parse(source).unwrap();
        let selection = HashMap::from([("env".into(), "dev".into())]);
        let core = core
            .select(&selection)
            .unwrap()
            .resolve_core_with_env(&HashMap::new());
        let adapter = adapter.select(&selection).unwrap().resolve();
        assert_eq!(core, adapter, "{source}");
    }
}

#[test]
fn owned_hocon_builder_loads_project_include_fixture() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../legacy/src/test/resources/project1/project1.conf");
    let core = DeferredConfig::parse_file_owned(&path).unwrap();
    let adapter = DeferredConfig::parse_file(&path).unwrap();
    let selection = HashMap::from([
        ("environment".into(), "production".into()),
        ("network".into(), "internal".into()),
    ]);
    assert_eq!(
        core.select(&selection).unwrap().resolve_core().unwrap(),
        adapter.select(&selection).unwrap().resolve().unwrap()
    );
}

#[test]
fn owned_hocon_builder_preserves_include_append_history() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/owned-include-root.conf");
    let core = DeferredConfig::parse_file_owned(&path)
        .unwrap()
        .resolve_core()
        .unwrap();
    let adapter = DeferredConfig::parse_file(&path)
        .unwrap()
        .resolve()
        .unwrap();
    assert_eq!(core, adapter);
}

#[test]
fn owned_hocon_builder_preserves_include_reset() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/owned-include-reset-root.conf");
    let core = DeferredConfig::parse_file_owned(&path)
        .unwrap()
        .resolve_core()
        .unwrap();
    let adapter = DeferredConfig::parse_file(&path)
        .unwrap()
        .resolve()
        .unwrap();
    assert_eq!(core, adapter);
}

#[test]
fn owned_hocon_builder_loads_servant_include_fixture() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../legacy/src/test/resources/servant/application.conf");
    let core = DeferredConfig::parse_file_owned(&path).unwrap();
    let adapter = DeferredConfig::parse_file(&path).unwrap();
    let selection = HashMap::from([("environment".into(), "development".into())]);
    assert_eq!(
        core.select(&selection).unwrap().resolve_core().unwrap(),
        adapter.select(&selection).unwrap().resolve().unwrap()
    );
}

#[test]
fn owned_builder_properties_include_matches_adapter() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/owned-properties-root.conf");
    let core = DeferredConfig::parse_file_owned(&path)
        .unwrap()
        .resolve_core()
        .unwrap();
    let adapter = DeferredConfig::parse_file(&path)
        .unwrap()
        .resolve()
        .unwrap();
    assert_eq!(core, adapter);
}

#[test]
fn owned_builder_extensionless_include_order_matches_adapter() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/owned-multi-root.conf");
    let core = DeferredConfig::parse_file_owned(&path)
        .unwrap()
        .resolve_core()
        .unwrap();
    let adapter = DeferredConfig::parse_file(&path)
        .unwrap()
        .resolve()
        .unwrap();
    assert_eq!(core, adapter);
}

#[test]
fn owned_builder_properties_followed_by_assignment_matches_adapter() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/owned-properties-after.conf");
    let core = DeferredConfig::parse_file_owned(&path)
        .unwrap()
        .resolve_core()
        .unwrap();
    let adapter = DeferredConfig::parse_file(&path)
        .unwrap()
        .resolve()
        .unwrap();
    assert_eq!(core, adapter);
}

#[test]
fn owned_pipeline_matches_public_selection_for_all_simple_cases() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../legacy/src/test/resources/simple-dimensional-config.conf");
    let core = DeferredConfig::parse_file_owned(&path).unwrap();
    let public = dimensional_config::DimensionalConfig::from_file_unresolved(&path).unwrap();
    let cases = [
        (Some("production"), Some("west"), Some("external")),
        (Some("production"), Some("east"), Some("internal")),
        (Some("stage"), Some("east"), Some("internal")),
        (Some("production"), Some("west"), None),
        (Some("stage"), Some("west"), None),
        (None, Some("west"), Some("external")),
        (Some("production"), None, None),
        (None, Some("east"), None),
        (None, None, Some("external")),
        (None, None, None),
    ];
    for (environment, cluster, network) in cases {
        let mut values = HashMap::new();
        let mut selector = public.selector();
        for (key, value) in [
            ("environment", environment),
            ("cluster", cluster),
            ("network", network),
        ] {
            if let Some(value) = value {
                values.insert(key.to_owned(), value.to_owned());
                selector.set(key, value);
            }
        }
        let actual = core.select(&values).unwrap().resolve_core().unwrap();
        let expected = selector.get_config().unwrap();
        for key in expected.keys() {
            let path = format!("\"{}\"", key.replace('\\', "\\\\").replace('"', "\\\""));
            assert_eq!(
                actual.get(&[key]),
                expected.get(&path).as_ref(),
                "{environment:?} {cluster:?} {network:?}: {key}"
            );
        }
        assert_eq!(actual.root().iter().count(), expected.keys().len());
    }
}
