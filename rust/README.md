# Dimensional Config for Rust

This crate selects dimension-specific HOCON values over a base configuration.
It is a Rust implementation of the Java library in this repository, currently
at version 0.1.0 and not published. Run it from the repository with Cargo:

```rust
use dimensional_config::DimensionalConfig;

let config = DimensionalConfig::from_string(r#"
    dimensions {
        dimension-keys = [env]
        available-dimensions { env = [dev, prod] }
    }
    greeting = hello
    "dimension:env=prod" { greeting = welcome }
"#)?;
let selected = config.selector().set("env", "prod").get_config()?;
assert_eq!(selected.get_string("greeting")?, "welcome");
# Ok::<(), Box<dyn std::error::Error>>(())
```

The same example is tested as a crate-level doctest. `from_string` and
`from_file` resolve substitutions during parsing; use their `_unresolved`
counterparts to resolve after selection. File loading supports relative includes.
If there is no non-null `dimensions` definition, selection returns the original
configuration unchanged, including its resolution state.

## Java parity and status

The API follows the Java definition, index, wildcard, rank and overlay model.
Unknown pattern values act as wildcards; unknown selector values act as unset.
Equal-rank precedence is not guaranteed. Rust returns errors for malformed
input where Java may throw. The Java fixture suites have Rust counterparts, but
full HOCON and Java loader parity is not guaranteed: in particular, Java
classpath and system-property loading are not provided. Unresolved selection
can work in cases where Java's Typesafe Config access fails. See `SPEC.md` for
the reference semantics and `LOAD-NOTES.md` for implementation caveats.

The crate uses a locally modified `hocon-parser` fork to preserve unresolved
values (see `vendor/hocon-parser/FORK.md`). Publishing requires a separately
decided solution for that path dependency; package metadata alone does not make
the crate publishable.

### Migration from the earlier Rust API

The top-level API now exposes `dimensional_config::Config` and
`dimensional_config::core::Value` instead of HOCON parser types.
`Config::get` and `get_list` return owned core values; the `value` field of a
dimension leaf is `Option<Value>` and is `None` for an unresolved value.
`Config::resolve()` no longer accepts parser-specific options.
Use `Config::from_string_unresolved` when passing an unresolved config to
`DimensionalConfig::from_config`. Error variants store messages, not parser
error values. These are breaking changes.

The top-level configuration, selection, merge, and substitution resolution now
use the owned deferred tree. The HOCON adapter supplies syntax parsing and
properties decoding. The owned resolver and builder have fixture and targeted
differential coverage, but complete HOCON compatibility is not established.
In particular, `x=1; x += b; x={a=1}` is rejected by the prior HOCON backend
but currently succeeds in the owned pipeline. Do not treat this migration as
compatible until the differential regression is fixed.

### Experimental core API

`dimensional_config::core` contains an ordered value tree, typed access using
literal path segments, a format adapter trait, and a selector for **resolved**
trees. For example, `config.get_string(&["server", "host"])` accesses a nested
key, while `config.get_string(&["server.host"])` accesses a literal dotted key.
The resolved-only `HoconAdapter` resolves during parsing. `core::deferred`
contains the owned representation used for selection before resolution;
`resolve_core` runs the owned resolver while `resolve` is a compatibility
bridge to the HOCON adapter. The owned implementation does not yet cover all
HOCON resolution semantics.
`DeferredConfig::assign` is an experimental core assignment operation with
nested history folding. `parse_owned` and `parse_file_owned` use an experimental
HOCON AST adapter and core assignment/include merging; not all
assignment/include semantics have been proven equivalent. Properties includes
use the adapter's properties parser. `parse` and `parse_file` remain available
as compatibility bridges using the adapter's builder.

```sh
cargo test --manifest-path rust/Cargo.toml
cargo clippy --manifest-path rust/Cargo.toml --all-targets -- -D warnings
```
