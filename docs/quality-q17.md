# Q17 quality work

The fuzz targets use nightly Rust and `cargo-fuzz`. From the repository root:

```sh
cargo +nightly fuzz run parsers -- -max_total_time=30
cargo +nightly fuzz run selector -- -max_total_time=30
```

These are short smoke runs, not evidence that a parser is safe. Fuzzing accepts
only UTF-8 input; the selector target also exercises a valid fixed configuration.
On the development host both commands failed to build `libfuzzer-sys` because
no C++ compiler (`c++`) is installed. Neither target has a clean run yet.

## Benchmark method

`cargo bench --manifest-path rust/Cargo.toml --bench load_select` runs 1,000
iterations against `legacy/src/test/resources/simple-dimensional-config.conf`.
The Java comparator is the legacy implementation using Typesafe Config 1.3.1:

```sh
mvn -f legacy/pom.xml -DskipTests package
javac -cp "legacy/target/classes:$HOME/.m2/repository/com/typesafe/config/1.3.1/config-1.3.1.jar" -d /tmp/opencode rust/benches/LegacyBaseline.java
java -cp "/tmp/opencode:legacy/target/classes:$HOME/.m2/repository/com/typesafe/config/1.3.1/config-1.3.1.jar" LegacyBaseline
```

On Linux x86-64, AMD EPYC 9355P (2 CPUs available), Rust 1.100.1 and
OpenJDK 8u514, the Rust run reported load 842,808 ns/op and select
194,476 ns/op; Java reported load 1,453,545 ns/op and select 479,983 ns/op.
This is a single informal run under concurrent build load, not a controlled
comparison: Java has a 1,000-iteration warmup whereas the Rust harness does not;
JIT, GC, and scheduler contention can materially affect the numbers. Do not use
these measurements as a performance claim.

Local coverage with `cargo llvm-cov --locked --manifest-path rust/Cargo.toml
--all-features --summary-only` reported 89.26% lines, 85.42% regions and
85.76% functions on Linux. The CI workflow generates an LCOV artifact and runs
a RustSec audit, but their results and the cross-platform matrix must be checked
on the committed head.
