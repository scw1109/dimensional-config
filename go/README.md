# Go binding (cgo)

The Go module wraps the Rust C ABI; it requires Go 1.21+, Rust and Cargo, a C compiler, and cgo enabled. On Linux or macOS, from the repository root:

```sh
cargo build --release --manifest-path rust/ffi/Cargo.toml
cd go
go test ./...
go run ./examples/selection
```

The example prints `welcome`. The build uses the release shared library under `rust/ffi/target/release` and embeds its absolute build-time path as an rpath. Build the native library first, and keep it at that path at runtime; when distributing a binary, arrange a compatible library and loader path for the deployment environment. The checked-in cgo linker settings support Linux and macOS, not Windows. Rebuild the native library after updating the source.

`Load(path, format)` reads a file (HOCON supports relative includes); `LoadString` reads text. Formats are `HOCON`, `JSON`, `TOML`, and `YAML`. `Selector` creates an independent selector, `Set` changes a dimension, and `GetInt`, `GetFloat`, `GetBool`, and `GetString` query it. Close every config and selector with `defer c.Close()`; selectors remain valid after their parent is closed. Calls on a handle are serialized and Close is idempotent. Paths are dot-separated literal segments, so keys containing dots cannot be addressed by getters. Unknown dimensions and values are silently ignored by the core. HOCON substitutions resolve during loading, before selection.

`ToMap` makes a deep copy of the entire selected tree, including literal-dot keys, nested maps, arrays, and nulls. All numbers are `encoding/json.Number` so integer precision is retained; use its `Int64`, `Float64`, or `String` methods as appropriate. Conversion reports an error if a core number cannot be represented as JSON. Missing paths and invalid inputs return errors; native errors include their C ABI status and diagnostic. Strings passed to the ABI must be valid UTF-8 without NUL. See `rust/ffi/README.md` for ABI semantics.
