# Cross-language conformance status

The existing suites exercise similar scenarios but are not a single shared
conformance corpus, and do not establish identical complete JSON results across
all five APIs.

| API | Input formats | Complete tree | HOCON substitution timing |
| --- | --- | --- | --- |
| Rust | HOCON, JSON, TOML, YAML (feature-gated) | Yes | Eager by default; unresolved constructors support selection first |
| Python | HOCON | `to_dict()` | Eager by default; `unresolved=True` supports selection first |
| Node | HOCON, JSON, TOML, YAML | `toObject()` (JSON-safe numbers) | Eager, before selection |
| Java | HOCON, JSON, TOML, YAML | No; scalar getters only | After selection |
| Go | HOCON, JSON, TOML, YAML | `ToMap()` (numbers represented as `json.Number`) | Eager, before selection |

All five can exercise scalar typed getters, selection and unknown values;
HOCON file includes, substitution errors and equal-rank ties are expressible
through their current APIs. Equal-rank conflicting leaves do not guarantee a
particular winner. Full JSON comparison in Java, non-HOCON input in Python,
and selection-dependent substitution parity across eager and deferred
bindings require a scope decision; none is claimed as covered by a common
corpus here.

The Rust workflow runs the existing Python, Node and Go suites, and the
separate Java workflow runs the Java JNI suite. CI results for a commit must
be verified on its own workflow runs.
