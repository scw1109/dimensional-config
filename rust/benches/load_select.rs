use dimensional_config::DimensionalConfig;
use std::hint::black_box;
use std::time::Instant;

const INPUT: &str = include_str!("../../legacy/src/test/resources/simple-dimensional-config.conf");

fn measure(name: &str, mut operation: impl FnMut(), iterations: u32) {
    let start = Instant::now();
    for _ in 0..iterations {
        operation();
    }
    println!(
        "{name}: {:.0} ns/op ({iterations} iterations)",
        start.elapsed().as_nanos() as f64 / f64::from(iterations)
    );
}

fn main() {
    let config = DimensionalConfig::from_string(INPUT).unwrap();
    measure(
        "load",
        || {
            black_box(DimensionalConfig::from_string(black_box(INPUT)).unwrap());
        },
        1000,
    );
    measure(
        "select",
        || {
            black_box(
                config
                    .selector()
                    .set("environment", "production")
                    .set("cluster", "west")
                    .get_config()
                    .unwrap(),
            );
        },
        1000,
    );
}
