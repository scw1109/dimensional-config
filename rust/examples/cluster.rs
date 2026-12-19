//! Run with `cargo run --example cluster` from the rust directory.
use dimensional_config::DimensionalConfig;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config =
        DimensionalConfig::from_string(include_str!("../tests/fixtures/scenarios/all.conf"))?;
    for value in ["us-west-1", "us-east-1", "eu-west-2"] {
        let selected = config.selector().set("cluster", value).get_config()?;
        println!("{value} => {}", selected.get_string("app.cluster")?);
    }
    Ok(())
}
