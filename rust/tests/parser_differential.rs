//! Compare the absorbed parser with the published upstream version underlying
//! the old fork. Fork-specific path editing and deferred snapshots are covered
//! by the existing deferred and public parity tests.
use std::collections::HashMap;

#[test]
fn common_parser_behavior_matches_upstream_1_14_4() {
    let cases = [
        "",
        "a = 1\nb = true\nc = null",
        "nested { a = 1, b = [one, two] }",
        "a = 1\na = 2\nb = ${a}",
        "a = [1, 2]\na += 3",
        "a = hello world\nb = ${?MISSING}",
        "\"a.b\" = 1\nx.y = 2",
        "a = ${missing}",
        "a = [1,",
        "[1,2]",
    ];
    let env = HashMap::new();
    // Captured by running parse_with_env on the actual pre-absorption fork at
    // 1fc0d8f3b7ad0e0facd5ecf2b443c412c4f30db1, with an empty environment.
    let snapshots: Vec<_> = include_str!("fixtures/parser-fork-1fc0d8f.txt")
        .lines()
        .collect();
    assert_eq!(snapshots.len(), cases.len());
    for (source, expected) in cases.into_iter().zip(snapshots) {
        let old = baseline_hocon::parse_with_env(source, &env);
        let new = dimensional_config::hocon::parse_with_env(source, &env);
        let snapshot = match &new {
            Ok(config) => format!(
                "ok {:?}",
                dimensional_config::hocon::_render_json_for_test(config)
            ),
            Err(error) => format!("err {:?}", error.to_string()),
        };
        assert_eq!(snapshot, expected, "pre-absorption fork: {source:?}");
        match (old, new) {
            (Ok(old), Ok(new)) => assert_eq!(
                baseline_hocon::_render_json_for_test(&old),
                dimensional_config::hocon::_render_json_for_test(&new),
                "{source}"
            ),
            (Err(_), Err(_)) => {}
            (old, new) => panic!("different results for {source:?}: {old:?} vs {new:?}"),
        }
    }
}
