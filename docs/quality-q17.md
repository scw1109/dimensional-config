# Q17 quality work

The fuzz targets use nightly Rust and `cargo-fuzz`. From the repository root:

```sh
cargo +nightly fuzz run parsers -- -max_total_time=30
cargo +nightly fuzz run selector -- -max_total_time=30
```

These are short smoke runs, not evidence that a parser is safe. Fuzzing accepts
only UTF-8 input; the selector target also exercises a valid fixed configuration.
The development host had no C++ compiler installed. A local compiler was
assembled without privilege by extracting Ubuntu `g++-13-x86-64-linux-gnu`
and `libstdc++-13-dev` packages under `/tmp/opencode/q17-cxx`. To use it on
that host, set `CXX` to its `usr/bin/x86_64-linux-gnu-g++-13`, `CXXFLAGS` to
the extracted compiler program and C++ header paths plus the system GCC 13
include path, and `LIBRARY_PATH` to a temporary directory containing a
`libstdc++.so` symlink to the system `libstdc++.so.6`. With this setup on
2026-12-19, both commands above exited successfully: parsers completed 28,878
executions in 31 seconds and selector completed 12,579 in 31 seconds. Both
started with empty corpora and ran concurrently; this is only a smoke test.

## Audit status

The initial `cargo audit` found RUSTSEC-2026-0177 and RUSTSEC-2025-0020
in `pyo3` 0.22.6. The Python binding now uses 0.29.3; a subsequent
`cargo audit` on 2026-12-19 exited 0 with no vulnerabilities, but still
reported RUSTSEC-2024-0449: `unsafe-libyaml` 0.2.11 is unmaintained.
It enters only through the optional YAML feature's deprecated `serde_yaml`.
Tifa [approved a temporary waiver](https://github.com/scw1109/questboard/issues/22#issuecomment-7867964132)
for this unmaintained warning only: the advisory is not a vulnerability, and
replacing the parser risks changing duplicate-key, tag, multi-document,
numeric and source-location behavior and needs a separate compatibility quest.
Revisit this waiver when a parser migration quest is undertaken or a
vulnerability advisory is issued. CI runs `cargo audit --deny warnings
--ignore RUSTSEC-2024-0449`; all vulnerabilities and other audit warnings
remain fatal. No fully clean audit is claimed.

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
