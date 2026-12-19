# Q3 load/strip compatibility and parser decision

## Runtime differential evidence

Java: OpenJDK 8, Typesafe Config 1.3.1 and the legacy Java sources.
From the repository root, with the jar downloaded from Maven Central:

```sh
mkdir -p /tmp/opencode/quest8-classes
javac -cp /tmp/opencode/m2/com/typesafe/config/1.3.1/config-1.3.1.jar -d /tmp/opencode/quest8-classes legacy/src/main/java/com/github/scw1109/config/*.java rust/probes/LoadProbe.java
java -cp /tmp/opencode/quest8-classes:/tmp/opencode/m2/com/typesafe/config/1.3.1/config-1.3.1.jar com.github.scw1109.config.LoadProbe legacy/src/test/resources/project1/project1.conf
cargo test --manifest-path rust/Cargo.toml --test load -- --nocapture
```

Observed on this worktree:

* `quoted-dot`: Java discovers `"literal.parent"."dimension:env=dev"."leaf.with.dot"` and leaves `{"literal.parent":{"keep":42}}`; Rust's `quoted_nested_segments_and_empty_objects` checks the same path and base.
* `null-only`: Java's entrySet contains no dimension leaf and leaves the null-only block; Rust's `null_leaves_are_not_discovered` checks this and the mixed-null case.
* `incidental` and `nested-dim`: Java discovers one leaf and strips the outer segment; Rust's `java_path_probe_cases` checks the same, including pattern `env=dev`. This does not establish general parity for arbitrary nested blocks.
* `embedded-quote`: Java fails with `ConfigException.BadPath` when stripping the malformed rendered path; Rust now rejects that dimension key too, with a Rust error rather than the same exception. Other escaped keys and prefix locations are not exhaustively verified.
* `project1`: Java produces production `app1.enable=true, app2.enable=true` and base `{"app1":{"enable":false},"app2":{"enable":false}}`; Rust's `project1_includes_merge_blocks_and_strip_all` checks two production leaves and exactly that base shape.
* Java builds with unresolved base `${missing}` or `${other}` and preserves an unresolved base; `withoutPath` also preserves it. A block containing `x=${other}` is stripped into a resolved base, but Java's `getValue` on that unresolved leaf throws `NotResolved`, so the attempted relocation fails. Rust's `unresolved_no_dimension_and_base_are_preserved` and `removing_only_unresolved_dimension_restores_resolved_base` cover those base cases.
* The complex Java probe preserves an unresolved base and resolves it to `greeting=hello world, n=12` after stripping, including concatenation and self-reference. Rust's `unresolved_leaf_relocation_and_base_resolution_preserve_history` checks the same values and additionally relocates an unresolved concatenation before resolving; Java's public `getValue` cannot perform that relocation. Rust also verifies unresolved file loading and relative project1 includes.

These tests do not cover all Java classpath loading, path escaping, optional
environment substitutions, fallback, selector application, or rank ties.
Empty objects have no leaves and are not discovered. Null leaves are skipped.

## Unresolved tree assessment and implementation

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

Implemented the extension as a local Apache-2.0 licensed fork under
`rust/vendor/hocon-parser`, based on the crates.io 1.14.4 source. Its public
`Config::without_segments` deletes literal segments directly from its own
unresolved tree, including the removed key's prior/reset metadata, and
`Config::copy_segments_to` copies an unresolved leaf and its own prior/reset
history into a new config without exposing unstable resolver types. Base
stripping now uses this API; the original config and each leaf's literal path
are retained for later relocation. An unresolved leaf's public `HoconValue`
view is only a placeholder, not an extractable representation; use the original
config and path with `copy_segments_to` to retain its full internal structure.
The fork is an ongoing maintenance burden; the extension should be upstreamed
and the vendored copy replaced when a compatible stable API is published.

`from_string` and `from_file` still resolve eagerly like the Java master fixture
loader; `from_string_unresolved`, `from_file_unresolved`, and `from_config`
preserve unresolved state. No-dimension `from_config` returns the input
unchanged. Relocation supports literal object paths and rejects non-object
intermediate destinations. It is not yet a selector implementation, and full
Java parity for fallback, environment overrides, priors inherited from ancestor
paths, quoted control characters, classpath fallbacks, and ties requires Q4
testing; moving a leaf out of a context can change relative substitution or
self-reference semantics. The tests demonstrate specific supported cases, not
a proof of all resolver invariants.
