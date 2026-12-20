# Architecture

The Rust engine owns the value tree, selection semantics and HOCON parser.
The dimensional selection API does not require parser types; the integrated
parser is also available separately as `dimensional_config::hocon`.

```mermaid
flowchart LR
  Input[HOCON / JSON / TOML / YAML] --> Formats[Format adapters]
  Formats --> IR[Owned value tree / deferred HOCON]
  IR --> Engine[Dimension selection and merge]
  Engine --> Rust[Rust API]
  Engine --> C[C ABI]
  Engine --> Py[Python / PyO3]
  Engine --> Node[Node / napi-rs]
  Engine --> JNI[Java / JNI]
  C --> Go[Go / cgo]
```

`rust/` contains the core crate: `src/core/formats.rs` and
`src/core/deferred/` contain format and deferred adapters; they are modules,
not separate crates. The C ABI is `rust/ffi/`, Python is `python/`, Node is
`rust/node/`, JNI is `java/jni/`, and Go is `go/`. Python, Node, and JNI call
Rust directly; Go calls the C ABI. The prior Java implementation has been
removed; see the [migration guide](../java/README.md). WASM is not implemented.

The root Cargo workspace groups Rust packages under one lockfile and target
directory. `cargo test` defaults to the core; use `-p` for a binding.
The parser is integrated into the core crate rather than a path dependency.
See its [attribution](../rust/HOCON-NOTICE.md) and the
[readiness report](PUBLISH-READINESS.md).

Selection overlays matching blocks by weighted rank. Equal-rank conflicts have
no guaranteed winner; unknown selector values act unset. Eager and deferred
HOCON entry points differ in substitution timing. The FFI, Go, and Node
format adapters use eager loading; Java's HOCON path is deferred. Python
offers both. See [Rust semantics](../rust/README.md), the
[format matrix](FORMATS.md), and [specification](../rust/SPEC.md).

The shared scenario fixtures and tests exercise the implementation but do not
prove complete HOCON parity or identical binding coverage. See the
[roadmap](ROADMAP.md) and [design decisions](adr/0001-rust-core.md).
