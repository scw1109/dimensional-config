# Changelog draft

## Unreleased

- Add opt-in JSON, TOML and YAML adapters for the resolved core API, format
  fixtures, diagnostics and dependency license audit. The default `hocon`
  feature controls the core HOCON adapter; the existing HOCON-backed APIs
  continue to require the parser even when default features are disabled.
- Add an experimental ordered core value tree, typed literal-path access,
  HOCON adapter, and resolved-tree dimensional selector.
- The top-level API now uses crate-owned `Config` and `core::Value` types, and
  error variants contain messages rather than parser error types. `get` and
  `get_list` return owned values, leaf values are optional while unresolved,
  and `resolve` no longer takes parser-specific options. This is breaking.
- Top-level configuration, selection, merging and resolution use the owned
  core pipeline; HOCON parsing and properties decoding remain adapter-backed.
  Full HOCON compatibility is not yet established.
- Preserve delayed object-merge and optional-override history when resolving,
  including errors from incompatible earlier assignment layers.
- Add a deferred tree that captures substitutions, assignment history and
  reset markers; the adapter-backed resolver remains available for comparisons.
- Add an experimental core-owned resolver for a subset of deferred expressions.
  It supports indexed environment lists and basic prefix self-references, but
  does not yet implement all assignment-history and fallback folding rules.
- Add initial self-reference prior folding and preserve fallback prior ordering;
  differential coverage remains incomplete.
- Splice eligible concatenation history, bound folded-history depth, and
  resolve basic nested object self-reference chains. Full core resolution
  parity remains unverified.
- Preserve earlier objects for absent optional prefix references, and look up
  fields in the final object expression before falling back to prior history.
- Add an experimental owned assignment operation that applies nested history
  folding.
- Add AST-to-owned-tree parsing and include merging, including properties
  includes via the adapter. Complete compatibility remains unverified.
