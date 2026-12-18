# Q3 load/strip compatibility and parser decision

## Runtime differential evidence

Java: OpenJDK 8, Typesafe Config 1.3.1 and the repository's Java sources.
From the repository root, with the jar downloaded from Maven Central:

```sh
mkdir -p /tmp/opencode/quest8-classes
javac -cp /tmp/opencode/m2/com/typesafe/config/1.3.1/config-1.3.1.jar -d /tmp/opencode/quest8-classes src/main/java/com/github/scw1109/config/*.java rust/probes/LoadProbe.java
java -cp /tmp/opencode/quest8-classes:/tmp/opencode/m2/com/typesafe/config/1.3.1/config-1.3.1.jar com.github.scw1109.config.LoadProbe src/test/resources/project1/project1.conf
cargo test --manifest-path rust/Cargo.toml --test load -- --nocapture
```

Observed on this worktree:

* `quoted-dot`: Java discovers `"literal.parent"."dimension:env=dev"."leaf.with.dot"` and leaves `{"literal.parent":{"keep":42}}`; Rust's `quoted_nested_segments_and_empty_objects` checks the same path and base.
* `null-only`: Java's entrySet contains no dimension leaf and leaves the null-only block; Rust's `null_leaves_are_not_discovered` checks this and the mixed-null case.
* `incidental` and `nested-dim`: Java discovers one leaf and strips the outer segment; Rust's `java_path_probe_cases` checks the same, including pattern `env=dev`. This does not establish general parity for arbitrary nested blocks.
* `embedded-quote`: Java fails with `ConfigException.BadPath` when stripping the malformed rendered path; Rust now rejects that dimension key too, with a Rust error rather than the same exception. Other escaped keys and prefix locations are not exhaustively verified.
* `project1`: Java produces production `app1.enable=true, app2.enable=true` and base `{"app1":{"enable":false},"app2":{"enable":false}}`; Rust's `project1_includes_merge_blocks_and_strip_all` checks two production leaves and exactly that base shape.
* Java builds with unresolved base `${missing}` or `${other}` and preserves an unresolved base; `withoutPath` also preserves it. A block containing `x=${other}` is stripped into a resolved base, but Java's `getValue` on that unresolved leaf throws `NotResolved`, so the attempted relocation fails. Rust currently rejects all dimensional unresolved inputs; `unresolved_no_dimension_is_preserved_but_dimensional_is_rejected` makes this explicit.

These tests do not cover all Java classpath loading, path escaping, optional
environment substitutions, fallback, selector application, or rank ties.
Empty objects have no leaves and are not discovered. Null leaves are skipped.

## Unresolved tree assessment and decision

`hocon-parser` 1.14.4's public `Config` holds a private `unresolved_tree` in
addition to its public-facing partial `HoconValue` tree. `Config::new` marks a
reconstructed tree resolved, and `get_config` constructs a new resolved config;
the public `HoconValue::Placeholder` is explicitly unstable and cannot retain
concatenation and prior-value history. Thus copying/removing partial HoconValue
nodes is not a sound unresolved-preserving adapter, including when a placeholder
appears in an unrelated subtree. The crate's resolver module is also explicitly
unstable, so using its internal ResObj directly violates SPEC's constraint.

A viable upstream extension would add stable segment-based `without_path` and
an opaque unresolved subtree/value handle plus `with_value` or relocation,
operating on the internal ResObj and retaining prior values, concatenations,
include context and resolution state. It needs tests for unresolved base and
selected references, optional substitutions, self-reference/prior values,
cross-path relocation, fallback and nested includes; no such API is currently
available. A local fork could implement the same operations, but requires
maintaining a parser fork and its resolver invariants; merely exposing nodes or
reconstructing a Config does not suffice. The alternative `hocon` 0.9.0 was
reconsidered against SPEC's inspection: its documented public loader finalizes
before returning a value and does not provide unresolved editing or fallback,
so it does not solve this requirement. A separate original-source adapter would
need to reproduce full include/merge and substitution semantics and is not a
safe small adapter.

Decision for this Q3 candidate: keep the provisional `hocon-parser` for resolved
file/string loading and explicit rejection of unresolved dimensional configs;
do not claim unresolved preservation or readiness for Q4. No-dimension inputs
passed to `from_config` are returned unchanged, including unresolved state.
This is a material SPEC limitation, not Java parity; acceptance or an upstream
extension/fork is required before a selector can meet the unresolved contract.
String and file constructors resolve eagerly like the Java master fixture
loader, so missing references can fail earlier than Java `buildFrom` on a
caller-provided unresolved config. The top-level quoted-key copying and unusual
control characters, Java classpath fallbacks, and ties remain unverified.
