//! Run with `cargo run --example environment` from the rust directory.
use dimensional_config::DimensionalConfig;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config =
        DimensionalConfig::from_string(include_str!("../tests/fixtures/scenarios/all.conf"))?;
    for value in ["prod", "staging", "dev"] {
        let selected = config.selector().set("environment", value).get_config()?;
        println!("{value} => {}", selected.get_string("app.environment")?);
    }
    Ok(())
}
