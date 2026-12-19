# Format matrix

| Format | Core feature | Default | Notable behavior |
| --- | --- | --- | --- |
| HOCON | `hocon` | Yes | Includes and substitutions; eager and deferred APIs differ |
| JSON | `json` | No | Arbitrary-precision number text, duplicate keys last wins |
| TOML | `toml` | No | No null; date/time values become strings |
| YAML | `yaml` | No | One document, string keys; duplicate keys and custom tags rejected |

Formats require an object root. Quote keys such as `"dimension:env=prod"`.
The non-HOCON adapters consume resolved values and do not implement HOCON
includes or substitutions. The top-level HOCON API still needs the vendored
parser even with `--no-default-features`. Node, C, Go and Java enable all
format adapters; Python currently exposes HOCON only. See the detailed
examples, conversions, error reporting and limitations in
[Rust formats](../rust/README.md#formats-and-features).
