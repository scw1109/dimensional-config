#![no_main]
use dimensional_config::{DefinedDimensions, DimensionItem, DimensionalConfig};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|input: &str| {
    let _ = DimensionItem::parse(input, &DefinedDimensions::default());
    let fixed = DimensionalConfig::from_string_unresolved(
        r#"dimensions { dimension-keys = [env, region], available-dimensions { env = [dev, prod], region = [west, east] } }
        value = base
        "dimension:env=dev" { value = dev }
        "dimension:region=west" { value = west }"#,
    ).unwrap();
    let _ = fixed.selector().set("env", input).set("region", input).get_config();
    if let Ok(config) = DimensionalConfig::from_string_unresolved(input) {
        let mut selector = config.selector();
        for key in &config.dimensions.dimension_keys {
            selector.set(key, input);
        }
        let _ = selector.get_config();
    }
});
