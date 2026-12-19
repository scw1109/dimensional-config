//! Run with `cargo run --example tenant` from the rust directory.
use dimensional_config::DimensionalConfig;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config =
        DimensionalConfig::from_string(include_str!("../tests/fixtures/scenarios/all.conf"))?;
    for value in ["client-1", "client-2"] {
        let selected = config.selector().set("tenant", value).get_config()?;
        println!("{value} => {}", selected.get_string("app.tenant")?);
    }
    Ok(())
}
