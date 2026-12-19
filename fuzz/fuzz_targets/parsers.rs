#![no_main]
use dimensional_config::core::{FormatAdapter, HoconAdapter, JsonAdapter, TomlAdapter, YamlAdapter};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|input: &str| {
    let _ = HoconAdapter.parse(input);
    let _ = JsonAdapter.parse(input);
    let _ = TomlAdapter.parse(input);
    let _ = YamlAdapter.parse(input);
    let _ = dimensional_config::DimensionalConfig::from_string_unresolved(input);
});
