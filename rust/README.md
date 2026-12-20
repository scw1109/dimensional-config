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

## Scenario conformance and examples

Run each example from the repository root with
`cargo run --manifest-path rust/Cargo.toml --example <name>`. The examples
and `tests/scenarios.rs` use the shared HOCON fixture
`tests/fixtures/scenarios/all.conf`.

| Scenario | Selector values | Example name |
| --- | --- | --- |
| Environment | prod, staging, dev | `environment` |
| Cluster | us-west-1, us-east-1, eu-west-2 | `cluster` |
| Locale | en-US, en-GB, zh-TW | `locale` |
| Tenant | client-1, client-2 | `tenant` |
| Canary | normal, canary-1, canary-10, canary-25, canary-50, canary-75 | `canary` |
| Bucket | normal, bucket-1, bucket-2 | `bucket` |

### Selection and precedence contract

Matching blocks from all selected dimensions compose over the base, preserving
nonconflicting fields. For conflicting leaves, larger rank wins: for `n` keys
in `dimension-keys`, a recognized constraint at zero-based position `i` adds
`(n - i) * n + i + 1`. Ranks are summed, not sorted solely by constraint count;
earlier keys have greater weight, but several later keys can outweigh one
earlier key. Matching higher-rank leaves are applied later. Equal-rank
conflicting leaves have **no guaranteed winner**; avoid relying on their order.
Nonconflicting equal-rank leaves still compose.

An unset selector or a selector value absent from its declared available list
silently acts unset: a block requiring that value does not match, while other
selected dimensions still apply. Setting an unknown value replaces any previous
value for that key. Unknown selector names are ignored. A declared selector key
without an available-values list is an error when set. Separately, an unknown
value or name *in a block pattern* acts as a wildcard, not as a selector error;
validate inputs externally if silent fallback is undesirable.

## Java parity and status

The API follows the Java definition, index, wildcard, rank and overlay model.
Unknown pattern values act as wildcards; unknown selector values act as unset.
Equal-rank precedence is not guaranteed. Rust returns errors for malformed
input where Java may throw. The Java fixture suites have Rust counterparts, but
full HOCON and Java loader parity is not guaranteed: in particular, Java
classpath and system-property loading are not provided. Unresolved selection
can work in cases where Java's Typesafe Config access fails. See `SPEC.md` for
the reference semantics and `LOAD-NOTES.md` for implementation caveats.

The crate owns an integrated HOCON parser to preserve unresolved
values (see [`HOCON-NOTICE.md`](HOCON-NOTICE.md)). The internal module choice
keeps a single independently publishable crate and avoids a coordinated
first publication of a parser dependency. The parser is exposed as
`dimensional_config::hocon`; its upstream-compatible surface is not a
promise of compatibility with future upstream releases.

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

### Formats and features

The resolved core selector accepts a `core::Config` produced by any enabled
`FormatAdapter`. The existing top-level HOCON API is unchanged.

| Format | Cargo feature | Adapter | Enabled by default |
| --- | --- | --- | --- |
| HOCON | `hocon` | `core::HoconAdapter` | yes |
| TOML | `toml` | `core::TomlAdapter` | no |
| YAML | `yaml` | `core::YamlAdapter` | no |
| JSON | `json` | `core::JsonAdapter` | no |

For example, enable `features = ["toml", "yaml", "json"]` in the dependency
declaration. `--no-default-features` removes the core HOCON adapter, but the
existing top-level and deferred HOCON APIs still use the bundled HOCON parser;
it is therefore still a dependency. Other features can be enabled independently.

```rust,ignore
use dimensional_config::core::{DimensionalConfig, FormatAdapter, JsonAdapter};
let input = r#"{"dimensions":{"dimension-keys":["env"],
  "available-dimensions":{"env":["dev","prod"]}},
  "greeting":"hello","dimension:env=prod":{"greeting":"welcome"}}"#;
let config = DimensionalConfig::from_config(JsonAdapter.parse(input)?)?;
let selected = config.selector().set("env", "prod").get_config()?;
assert_eq!(selected.get_string(&["greeting"])?, "welcome");
# Ok::<(), Box<dyn std::error::Error>>(())
```

Equivalent dimension definitions and override blocks:

```hocon
dimensions {
  dimension-keys = [env]
  available-dimensions { env = [dev, prod] }
}
greeting = hello
"dimension:env=prod" { greeting = welcome }
```

```toml
greeting = "hello"
[dimensions]
dimension-keys = ["env"]
[dimensions.available-dimensions]
env = ["dev", "prod"]
["dimension:env=prod"]
greeting = "welcome"
```

```yaml
dimensions:
  dimension-keys: [env]
  available-dimensions:
    env: [dev, prod]
greeting: hello
"dimension:env=prod":
  greeting: welcome
```

```json
{
  "dimensions": {
    "dimension-keys": ["env"],
    "available-dimensions": {"env": ["dev", "prod"]}
  },
  "greeting": "hello",
  "dimension:env=prod": {"greeting": "welcome"}
}
```

Dimension block keys are literal keys and may occur inside nested objects.
Quote them as shown; TOML needs quotes because `:` and `=` are not valid bare
key characters. JSON always requires quoted keys. Use the syntax native to
each format, not HOCON includes or substitutions in the other three formats.
The adapters parse UTF-8 text and require an object root; `parse_file` reads
the named file and reports its path on errors. Parser diagnostics include the
format and, when provided by the parser, a line and column. If the YAML parser
does not provide a location, the error explicitly says so; I/O errors have no
input position.

TOML has no null value; its date/time values become core strings and numeric
values are normalized by the TOML parser. JSON preserves arbitrary-precision
number text and source object order; duplicate JSON keys use the last value.
YAML accepts one document and string mapping keys, rejects duplicate keys and
custom tags, and converts numbers through the YAML parser's integer/floating
types. As with HOCON, the core selector operates on resolved values. The
optional parsers' dependencies and license audit are in `DEPENDENCIES.md`.

```sh
cargo test --manifest-path rust/Cargo.toml
cargo clippy --manifest-path rust/Cargo.toml --all-targets -- -D warnings
```
