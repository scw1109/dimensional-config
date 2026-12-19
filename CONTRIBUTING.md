# Contributing

Use a current stable Rust toolchain; language bindings additionally need the
tools listed in the [quickstarts](README.md#quickstarts). Start with the
[architecture](docs/ARCHITECTURE.md) and [spec](rust/SPEC.md). Preserve
fixture coverage and explain any compatibility change.

```sh
cargo test --locked
cargo test --locked --all-features
cargo clippy --locked --all-targets --all-features -- -D warnings
cargo doc --locked --all-features --no-deps
```

Run the relevant language quickstart tests after binding changes and the
[C smoke test](rust/ffi/README.md) after FFI changes. Check documentation
links and describe untested platforms. Keep changelog and version-policy
implications explicit. The workspace lockfile is `Cargo.lock`; do not publish
packages without an owner decision.
