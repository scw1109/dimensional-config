//! Run with `cargo run --example canary` from the rust directory.
use dimensional_config::DimensionalConfig;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config =
        DimensionalConfig::from_string(include_str!("../tests/fixtures/scenarios/all.conf"))?;
    for value in [
        "normal",
        "canary-1",
        "canary-10",
        "canary-25",
        "canary-50",
        "canary-75",
    ] {
        let selected = config.selector().set("canary", value).get_config()?;
        println!("{value} => {}", selected.get_string("app.canary")?);
    }
    Ok(())
}
