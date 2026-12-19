# Changelog draft

## Unreleased

- Add an experimental ordered core value tree, typed literal-path access,
  HOCON adapter, and resolved-tree dimensional selector.
- The original top-level API remains unchanged for now; the core API is not a
  complete migration of the existing API.
- Add an experimental deferred tree that captures substitutions, assignment
  history, and reset markers from the HOCON adapter; its selector and resolver
  bridge are incomplete and do not yet replace the existing API.
- Add an experimental core-owned resolver for a subset of deferred expressions.
  It supports indexed environment lists and basic prefix self-references, but
  does not yet implement all assignment-history and fallback folding rules.
- Add initial self-reference prior folding and preserve fallback prior ordering;
  differential coverage remains incomplete and the legacy API is unchanged.
- Splice eligible concatenation history, bound folded-history depth, and
  resolve basic nested object self-reference chains. Included-object building
  still uses the adapter, and full core resolution parity remains unverified.
- Preserve earlier objects for absent optional prefix references, and look up
  fields in the final object expression before falling back to prior history.
- Add an experimental owned assignment operation that applies nested history
  folding.
- Add experimental AST-to-owned-tree parsing and include merging, including
  properties includes via the adapter. Complete compatibility remains
  unsupported; the established constructors continue to use the adapter's builder.
