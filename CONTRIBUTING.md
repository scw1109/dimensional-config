# Contributing

Read the [code of conduct](CODE_OF_CONDUCT.md), [architecture](docs/ARCHITECTURE.md)
and [specification](rust/SPEC.md). Report security issues privately as described
in [SECURITY.md](SECURITY.md). For other changes, open an issue to discuss scope,
then submit a focused pull request using the provided template.

## Development and tests

Clone the repository and install stable Rust, Cargo, clippy and a native build
toolchain. From the repository root:

```sh
cargo test --locked
cargo test --locked --all-features
cargo clippy --locked --all-targets --all-features -- -D warnings
cargo doc --locked --all-features --no-deps
```

For binding changes also run the relevant commands:

- **Python:** Python 3.8+, maturin and pytest; follow the virtual environment,
  build and pytest commands in [python/README.md](python/README.md).
- **Node.js:** Node 18+; run `npm run build` and `npm test` in `rust/node`.
- **Java:** JDK 8+, Maven 3 and Rust; run
  `cargo build --locked --manifest-path java/jni/Cargo.toml` and `mvn test`.
- **Go:** Go 1.21+, cgo and a C compiler; on Linux/macOS run
  `cargo build --locked --release --manifest-path rust/ffi/Cargo.toml`, then
  `go test ./...` in `go`.
- **C ABI:** run the [C smoke test](rust/ffi/README.md) after FFI changes.

## Review and releases

Explain behavior and compatibility changes, preserve fixture coverage, update
docs and changelog where appropriate, and list tests and untested platforms in
the PR. Maintainers review changes and may request revisions; CI must pass
before merging. The workspace lockfile is `Cargo.lock`.

The docs workflow builds a site without deploying it. The release workflow
defaults to a dry run; an explicit manual non-dry-run creates a GitHub draft
release from an existing tag. Neither workflow publishes packages or deploys
docs. Do not publish or enable deployment without an owner decision.
