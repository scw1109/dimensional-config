# Cross-language conformance status

`tests/conformance/cases.json` is the shared case list and expected JSON.
Rust runs all cases with all format features enabled. The bindings run the
same cases within the limits below; Java verifies the corresponding scalar
leaves but cannot detect additional keys or compare whole trees.

| API | Input formats | Complete tree | HOCON substitution timing |
| --- | --- | --- | --- |
| Rust | HOCON, JSON, TOML, YAML (feature-gated) | Yes | Eager by default; unresolved constructors support selection first |
| Python | HOCON | `to_dict()` | Eager by default; `unresolved=True` supports selection first |
| Node | HOCON, JSON, TOML, YAML | `toObject()` (JSON-safe numbers) | Eager, before selection |
| Java | HOCON, JSON, TOML, YAML | No; scalar getters only | After selection |
| Go | HOCON, JSON, TOML, YAML | `ToMap()` (numbers represented as `json.Number`) | Eager, before selection |

All five can exercise scalar typed getters, selection, unknown values,
HOCON includes, missing and cyclic substitutions, and equal-rank ties.
The tie case explicitly allows either winner while requiring both unrelated
leaves. The Python harness reports exactly three skipped cases
(`json-combined`, `toml-combined`, `yaml-combined`) because the public Python
API accepts only HOCON; a changed set fails its skip check. Java runs every
case, but reports exactly five skipped `app.tags` array comparisons because
its API has only scalar getters; any unexpected case or path fails. Rust,
Node and Go skip no corpus cases. Adding a new case must not silently widen
the Python or Java allowlists.

Full JSON comparison in Java, non-HOCON input in Python, and consistent
selection-dependent substitution timing across eager and deferred bindings
remain separate API-parity work. The corpus does not assert parity for
selection-dependent substitutions.

The Rust workflow runs the existing Python, Node and Go suites, and the
separate Java workflow runs the Java JNI suite. CI results for a commit must
be verified on its own workflow runs.
