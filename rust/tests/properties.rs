use dimensional_config::core::{Object, Value};
use dimensional_config::{DimensionItem, DimensionalConfig};
use proptest::prelude::*;

proptest! {
    #[test]
    fn merge_preserves_higher_and_fills_lower(a in any::<i64>(), b in any::<i64>()) {
        let mut high = Object::new();
        high.insert("shared".into(), Value::Number(a.to_string()));
        let mut low = Object::new();
        low.insert("shared".into(), Value::Number(b.to_string()));
        low.insert("other".into(), Value::Bool(true));
        let merged = high.with_fallback(&low);
        prop_assert_eq!(merged.get("shared"), high.get("shared"));
        prop_assert_eq!(merged.get("other"), low.get("other"));
        prop_assert_eq!(high.with_fallback(&Object::new()), high);
    }

    #[test]
    fn rank_increases_when_a_constraint_is_added(bits in prop::collection::vec(any::<bool>(), 1..12), index in 0usize..12) {
        let index = index % bits.len();
        let mut values: Vec<_> = bits.iter().map(|b| b.then_some(0)).collect();
        values[index] = None;
        let lower = DimensionItem::new(String::new(), values.clone());
        values[index] = Some(0);
        let higher = DimensionItem::new(String::new(), values.clone());
        prop_assert!(higher.rank() > lower.rank());
        prop_assert!(higher.matches(&values));
        prop_assert!(lower.matches(&values));
    }

    #[test]
    fn selected_overlay_keeps_unrelated_base(a in any::<i32>(), b in any::<i32>()) {
        let input = format!(r#"dimensions {{ dimension-keys = [env], available-dimensions {{ env = [dev] }} }}
            app {{ keep = {a}, value = 0 }}
            "dimension:env=dev" {{ app.value = {b} }}"#);
        let config = DimensionalConfig::from_string(&input).unwrap();
        let selected = config.selector().set("env", "dev").get_config().unwrap();
        prop_assert_eq!(selected.get_i64("app.keep").unwrap(), i64::from(a));
        prop_assert_eq!(selected.get_i64("app.value").unwrap(), i64::from(b));
    }
}
