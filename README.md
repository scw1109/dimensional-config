# Dimensional Config

[![Rust CI](https://github.com/scw1109/dimensional-config/actions/workflows/rust.yml/badge.svg)](https://github.com/scw1109/dimensional-config/actions/workflows/rust.yml)
[![Java CI](https://github.com/scw1109/dimensional-config/actions/workflows/java.yml/badge.svg)](https://github.com/scw1109/dimensional-config/actions/workflows/java.yml)
[![Rust line coverage](https://img.shields.io/endpoint?url=https%3A%2F%2Fscw1109.github.io%2Fdimensional-config%2Fbadge.json)](https://scw1109.github.io/dimensional-config/)
[![License: Apache-2.0](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](LICENSE-2.0.txt)

Coverage shows the latest successfully published default-branch measurement,
not necessarily the current commit; it is unavailable until the first deployment.

Select and merge configuration by environment, locale, tenant and other
dimensions. The engine is Rust; HOCON is the default and JSON, TOML and YAML
are optional formats. Bindings are unpublished and built from source.

```text
HOCON / JSON / TOML / YAML -> Rust formats -> owned core -> Rust
                                                   |-----> Python / Node / Java
                                                   `-----> C ABI -> Go
```

## Quickstarts

Clone this repository and run commands from its root. Builds need network
access for dependencies and a Rust toolchain with Cargo.

### Rust

```sh
git clone https://github.com/scw1109/dimensional-config.git
cd dimensional-config
cargo test --locked
cargo run --locked --example environment
```

The example selects production and prints the scenario result. See
[Rust usage and API](rust/README.md), or run `cargo doc --locked --all-features --no-deps --open`.
To use from a local checkout, set `dimensional-config = { path = "/path/to/dimensional-config/rust" }`
in your Cargo manifest. This is not yet a published crate.

### Python

Requires Python 3.8+, `venv`, and a native build toolchain.

```sh
python3 -m venv python/.venv
python/.venv/bin/pip install maturin pytest
VIRTUAL_ENV="$PWD/python/.venv" python/.venv/bin/maturin develop --manifest-path python/Cargo.toml
python/.venv/bin/pytest python/tests
python/.venv/bin/python python/examples/selection.py
```

[Python API and build details](python/README.md).

### Node.js

Requires Node.js 18+ and a native linker.

```sh
cd rust/node
npm run build
npm test
npm run example
```

[Node API and build details](rust/node/README.md).

### Java

Requires JDK 8+, Maven and a native linker for the JVM's platform.

```sh
cargo build --locked -p dimensional-config-jni
mvn test
```

[Java API, native loading and migration](java/README.md).

### Go

Requires Go 1.21+, a C compiler and cgo; the checked-in linker setup supports
Linux and macOS.

```sh
cargo build --locked --release -p dimensional-config-ffi
cd go
go test ./...
go run ./examples/selection
```

[Go API and native loading](go/README.md); [C ABI](rust/ffi/README.md).

## Documentation

- [Architecture and workspace](docs/ARCHITECTURE.md)
- [Format matrix](docs/FORMATS.md) and [scenario cookbook](docs/COOKBOOK.md)
- [Contributing](CONTRIBUTING.md), [changelog](CHANGELOG.md) and [semver policy](docs/SEMVER.md)
- [Publish readiness and blockers](docs/PUBLISH-READINESS.md)
- [Java adapter and migration guide](java/README.md)

Licensed under [Apache 2.0](LICENSE-2.0.txt). No publication is authorized.
