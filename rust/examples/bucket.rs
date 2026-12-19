//! Run with `cargo run --example bucket` from the rust directory.
use dimensional_config::DimensionalConfig;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config =
        DimensionalConfig::from_string(include_str!("../tests/fixtures/scenarios/all.conf"))?;
    for value in ["normal", "bucket-1", "bucket-2"] {
        let selected = config.selector().set("bucket", value).get_config()?;
        println!("{value} => {}", selected.get_string("app.bucket")?);
    }
    Ok(())
}
