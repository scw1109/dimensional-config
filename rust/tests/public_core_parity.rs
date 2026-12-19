use dimensional_config::{
    core::{Object, Value},
    DimensionalConfig,
};

fn convert(value: &hocon::HoconValue) -> Value {
    match value {
        hocon::HoconValue::Object(fields) => {
            let mut result = Object::new();
            for (key, value) in fields {
                result.insert(key.clone(), convert(value));
            }
            Value::Object(result)
        }
        hocon::HoconValue::Array(values) => Value::Array(values.iter().map(convert).collect()),
        hocon::HoconValue::Scalar(value) => match value.value_type {
            hocon::ScalarType::Null => Value::Null,
            hocon::ScalarType::Boolean => Value::Bool(value.raw.parse().unwrap()),
            hocon::ScalarType::Number => Value::Number(value.raw.clone()),
            hocon::ScalarType::String => Value::String(value.raw.clone()),
            _ => panic!("unexpected scalar"),
        },
        _ => panic!("unexpected unresolved value"),
    }
}

#[test]
fn eager_public_values_match_hocon_reference() {
    let cases = [
        "a=1\nb=${a}",
        "a={x=base}\na=${a} {x=new,y=${a.x}}",
        "items=[old]\nitems=[reset]\nitems += after",
        "a=[one]\na=[${a},two]",
        "a={x=one}\na.x=${a.x}two\na=${a}",
        "a={b=1}\na=${?Q8_UNLIKELY_MISSING}",
        "a=one\na=${a}two\na=${a}three",
        "a={x=one}\na={x=two,prev=${a}}",
        "a={x=one}\na.x=${a.x}two\na={y=three}\na={z=four}",
        "a=[a]\na += b\na += c",
        "a={x=one}\na=${?a.missing}",
    ];
    for source in cases {
        let expected = hocon::parse(source).unwrap();
        let actual = DimensionalConfig::from_string(source)
            .unwrap()
            .selector()
            .get_config()
            .unwrap();
        assert_eq!(actual.keys(), expected.keys(), "{source}");
        for key in expected.keys() {
            let path = format!("\"{}\"", key.replace('\\', "\\\\").replace('"', "\\\""));
            assert_eq!(
                actual.get(&path),
                expected.get(&path).map(convert),
                "{source}; {key}"
            );
        }
    }
}

#[test]
fn optional_missing_override_retains_prior_value() {
    let config = DimensionalConfig::from_string_unresolved(
        "dimensions {}\nport=6666\nport=${?Q8_UNLIKELY_MISSING}",
    )
    .unwrap();
    assert_eq!(
        config
            .selector()
            .get_config()
            .unwrap()
            .get_i64("port")
            .unwrap(),
        6666
    );
}

#[test]
fn path_and_numeric_object_access_match_reference() {
    let source = r#"
        "literal.dot" { "quoted\"key" = 7 }
        indexed { 2=two, 0=zero, 01=ignored, label=ignored }
    "#;
    let expected = hocon::parse(source).unwrap();
    let actual = DimensionalConfig::from_string(source)
        .unwrap()
        .selector()
        .get_config()
        .unwrap();
    let path = r#""literal.dot"."quoted\"key""#;
    assert_eq!(
        actual.get_i64(path).unwrap(),
        expected.get_i64(path).unwrap()
    );
    assert_eq!(
        actual.get_list("indexed").unwrap(),
        expected
            .get_list("indexed")
            .unwrap()
            .iter()
            .map(convert)
            .collect::<Vec<_>>()
    );
}

#[test]
fn assignment_sequence_differential() {
    let assignments = [
        "x=1",
        "x=two",
        "x=${?x}z",
        "x=[a]",
        "x += b",
        "x={a=1}",
        "x={b=${?x.a}}",
        "x=${?Q8_DIFFERENTIAL_MISSING}",
    ];
    for first in assignments {
        for second in assignments {
            for third in assignments {
                let source = format!("{first}\n{second}\n{third}");
                let expected = hocon::parse(&source);
                let actual = DimensionalConfig::from_string(&source);
                match (expected, actual) {
                    (Ok(expected), Ok(actual)) => {
                        let selected = actual.selector().get_config().unwrap();
                        assert_eq!(
                            selected.get("x"),
                            expected.get("x").map(convert),
                            "{source}"
                        );
                    }
                    (Err(_), Err(_)) => {}
                    (expected, actual) => panic!("{source}: adapter={expected:?}, core={actual:?}"),
                }
            }
        }
    }
}
