//! Core-model ports of SimpleDimensionalConfigTest using its fixture's dimensions
//! and block patterns. They assert matches/order, not out-of-scope config merging.
use dimensional_config::{DefinedDimensions, DimensionError, DimensionItem};
use std::collections::HashMap;

fn definitions() -> DefinedDimensions {
    DefinedDimensions {
        dimension_keys: ["environment", "cluster", "network"]
            .map(str::to_owned)
            .to_vec(),
        available_dimensions: [
            ("environment", vec!["stage", "production"]),
            ("cluster", vec!["west", "east"]),
            ("network", vec!["internal", "external"]),
        ]
        .into_iter()
        .map(|(k, v)| (k.to_owned(), v.into_iter().map(str::to_owned).collect()))
        .collect(),
    }
}
fn map(values: &[(&str, &str)]) -> HashMap<String, String> {
    values
        .iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect()
}
fn item(pattern: &str) -> DimensionItem {
    DimensionItem::parse(&format!("\"dimension:{pattern}\".leaf"), &definitions()).unwrap()
}
fn matched(values: &[(&str, &str)]) -> Vec<&'static str> {
    let patterns = [
        "network=external",
        "network=internal",
        "cluster=east",
        "cluster=west",
        "environment=production",
        "environment=stage",
        "network=internal;environment=stage",
        "network=internal;environment=production",
        "network=external;environment=production",
    ];
    let index = definitions().build_index(&map(values)).unwrap();
    let mut items: Vec<_> = patterns
        .into_iter()
        .map(|p| (p, item(p)))
        .filter(|(_, i)| i.matches(&index))
        .collect();
    items.sort_by_key(|(_, i)| i.rank());
    items.into_iter().map(|(p, _)| p).collect()
}

// SimpleDimensionalConfigTest.testConfig_default and testConfig_production_west.
#[test]
fn java_default_and_production_west() {
    assert!(matched(&[]).is_empty());
    assert_eq!(
        matched(&[("environment", "production"), ("cluster", "west")]),
        ["cluster=west", "environment=production"]
    );
}
// SimpleDimensionalConfigTest.testConfig_stage_east_internal and production variants.
#[test]
fn java_three_dimension_precedence() {
    assert_eq!(
        matched(&[
            ("environment", "stage"),
            ("cluster", "east"),
            ("network", "internal")
        ]),
        [
            "network=internal",
            "cluster=east",
            "environment=stage",
            "network=internal;environment=stage"
        ]
    );
    assert_eq!(
        matched(&[
            ("environment", "production"),
            ("cluster", "west"),
            ("network", "external")
        ]),
        [
            "network=external",
            "cluster=west",
            "environment=production",
            "network=external;environment=production"
        ]
    );
    assert_eq!(
        matched(&[
            ("environment", "production"),
            ("cluster", "east"),
            ("network", "internal")
        ])
        .last(),
        Some(&"network=internal;environment=production")
    );
}
// SimpleDimensionalConfigTest.testConfig_west_external and single dimension cases.
#[test]
fn java_partial_selectors() {
    assert_eq!(
        matched(&[("cluster", "west"), ("network", "external")]),
        ["network=external", "cluster=west"]
    );
    assert_eq!(
        matched(&[("environment", "production")]),
        ["environment=production"]
    );
    assert_eq!(matched(&[("cluster", "east")]), ["cluster=east"]);
    assert_eq!(matched(&[("network", "external")]), ["network=external"]);
    assert_eq!(
        matched(&[("environment", "stage"), ("cluster", "west")]),
        ["cluster=west", "environment=stage"]
    );
}
#[test]
fn java_parse_quirks_and_errors() {
    let dims = definitions();
    let parsed = DimensionItem::parse(
        "servant.\"dimension:network=external;environment=stage;network=internal=ignored;\".leaf",
        &dims,
    )
    .unwrap();
    assert_eq!(
        parsed.pattern(),
        "network=external;environment=stage;network=internal=ignored;"
    );
    assert_eq!(parsed.dimension_index(), [Some(0), None, Some(0)]);
    assert_eq!(parsed.rank(), 16);
    for path in [
        "\"dimension:a\"",
        "\"dimension:a=\"",
        "\"dimension:=\"",
        "\"dimension:\"",
    ] {
        assert!(matches!(
            DimensionItem::parse(path, &dims),
            Err(DimensionError::InvalidPair(_))
        ));
    }
    assert_eq!(
        DimensionItem::parse("other", &dims),
        Err(DimensionError::MissingPrefix)
    );
    assert_eq!(
        DimensionItem::parse("dimension:a=b", &dims),
        Err(DimensionError::MissingClosingQuote)
    );
}
#[test]
fn wildcard_unknown_values_and_missing_lists() {
    let dims = definitions();
    let unknown = item("environment=unknown;ignored=value");
    assert_eq!(unknown.rank(), 0);
    assert!(unknown.matches(
        &dims
            .build_index(&map(&[("environment", "production")]))
            .unwrap()
    ));
    assert!(!item("environment=production").matches(
        &dims
            .build_index(&map(&[("environment", "unknown")]))
            .unwrap()
    ));
    assert!(!item("environment=production").matches(&[]));
    let missing = DefinedDimensions {
        dimension_keys: vec!["x".into()],
        ..Default::default()
    };
    assert_eq!(missing.build_index(&map(&[])).unwrap(), [None]);
    assert_eq!(
        missing.build_index(&map(&[("x", "y")])),
        Err(DimensionError::MissingAvailableDimension("x".into()))
    );
}
#[test]
fn rank_is_weighted_sum_not_count_first() {
    assert_eq!(
        (
            item("environment=stage").rank(),
            item("cluster=east").rank(),
            item("network=internal").rank()
        ),
        (10, 8, 6)
    );
    assert!(item("cluster=east;network=internal").rank() > item("environment=stage").rank());
    assert_eq!(
        item("environment=stage;network=internal").rank(),
        item("network=internal;environment=stage").rank()
    );
}
