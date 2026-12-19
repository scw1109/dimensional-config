use dimensional_config::{DefinedDimensions, DimensionItem, DimensionalConfig};

fn config() -> DimensionalConfig {
    DimensionalConfig::from_string(include_str!("fixtures/scenarios/all.conf")).unwrap()
}

fn check_scenario(key: &str, values: &[&str]) {
    let config = config();
    assert_eq!(
        config
            .selector()
            .get_config()
            .unwrap()
            .get_string(&format!("app.{key}"))
            .unwrap(),
        "default"
    );
    for value in values {
        let selected = config.selector().set(key, *value).get_config().unwrap();
        assert_eq!(selected.get_string(&format!("app.{key}")).unwrap(), *value);
        assert_eq!(selected.get_string("app.retained").unwrap(), "base");
    }
}

#[test]
fn environment() {
    check_scenario("environment", &["prod", "staging", "dev"]);
}
#[test]
fn cluster() {
    check_scenario("cluster", &["us-west-1", "us-east-1", "eu-west-2"]);
}
#[test]
fn locale() {
    check_scenario("locale", &["en-US", "en-GB", "zh-TW"]);
}
#[test]
fn tenant() {
    check_scenario("tenant", &["client-1", "client-2"]);
}
#[test]
fn canary() {
    check_scenario(
        "canary",
        &[
            "normal",
            "canary-1",
            "canary-10",
            "canary-25",
            "canary-50",
            "canary-75",
        ],
    );
}
#[test]
fn bucket() {
    check_scenario("bucket", &["normal", "bucket-1", "bucket-2"]);
}

#[test]
fn composition_and_weighted_rank() {
    let config = config();
    let mut selector = config.selector();
    selector
        .set("environment", "prod")
        .set("cluster", "us-west-1")
        .set("locale", "en-GB")
        .set("tenant", "client-1")
        .set("canary", "canary-25")
        .set("bucket", "bucket-2");
    let result = selector.get_config().unwrap();
    for (key, value) in [
        ("environment", "prod"),
        ("cluster", "us-west-1"),
        ("locale", "en-GB"),
        ("tenant", "client-1"),
        ("canary", "canary-25"),
        ("bucket", "bucket-2"),
        ("winner", "combined"),
        ("retained", "base"),
    ] {
        assert_eq!(result.get_string(&format!("app.{key}")).unwrap(), value);
    }
    assert_eq!(
        config
            .selector()
            .set("environment", "prod")
            .set("cluster", "us-west-1")
            .get_config()
            .unwrap()
            .get_string("app.winner")
            .unwrap(),
        "environment"
    );
    assert_eq!(
        config
            .selector()
            .set("environment", "prod")
            .set("locale", "en-GB")
            .set("tenant", "client-1")
            .get_config()
            .unwrap()
            .get_string("app.winner")
            .unwrap(),
        "locale-tenant"
    );
}

#[test]
fn equal_rank_conflict_has_no_guaranteed_winner() {
    let input = r#"
      dimensions { dimension-keys = [a,b,c,d,e,f], available-dimensions { a=[x], b=[x], c=[x], d=[x], e=[x], f=[x] } }
      winner = base
      "dimension:a=x;f=x" { winner = af, only_af = yes }
      "dimension:b=x;e=x" { winner = be, only_be = yes }
    "#;
    let config = DimensionalConfig::from_string(input).unwrap();
    let dims: &DefinedDimensions = &config.dimensions;
    let a = DimensionItem::parse("\"dimension:a=x;f=x\"", dims).unwrap();
    let b = DimensionItem::parse("\"dimension:b=x;e=x\"", dims).unwrap();
    assert_eq!(a.rank(), b.rank());
    let result = config
        .selector()
        .set("a", "x")
        .set("b", "x")
        .set("e", "x")
        .set("f", "x")
        .get_config()
        .unwrap();
    assert!(["af", "be"].contains(&result.get_string("winner").unwrap().as_str()));
    assert!(result.get_bool("only_af").unwrap());
    assert!(result.get_bool("only_be").unwrap());
}

#[test]
fn unknown_and_unset_selectors() {
    let config = config();
    let unset = config
        .selector()
        .set("cluster", "us-west-1")
        .get_config()
        .unwrap();
    let unknown = config
        .selector()
        .set("cluster", "us-west-1")
        .set("environment", "typo")
        .set("not-a-dimension", "anything")
        .get_config()
        .unwrap();
    assert_eq!(unset, unknown);
    let mut selector = config.selector();
    selector.set("environment", "prod");
    assert_eq!(
        selector
            .get_config()
            .unwrap()
            .get_string("app.environment")
            .unwrap(),
        "prod"
    );
    selector.set("environment", "typo");
    assert_eq!(
        selector
            .get_config()
            .unwrap()
            .get_string("app.environment")
            .unwrap(),
        "default"
    );
}
