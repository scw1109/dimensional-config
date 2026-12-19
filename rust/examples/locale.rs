//! Run with `cargo run --example locale` from the rust directory.
use dimensional_config::DimensionalConfig;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config =
        DimensionalConfig::from_string(include_str!("../tests/fixtures/scenarios/all.conf"))?;
    for value in ["en-US", "en-GB", "zh-TW"] {
        let selected = config.selector().set("locale", value).get_config()?;
        println!("{value} => {}", selected.get_string("app.locale")?);
    }
    Ok(())
}
