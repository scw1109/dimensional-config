# Changelog

## Unreleased

- The YAML adapter uses serde-saphyr rather than serde_yaml and requires Rust
  1.89 when the `yaml` feature is enabled. Explicit `!!timestamp` values,
  previously returned as strings, now produce an error; quote the value without
  the tag to retain a string. Diagnostics and exact source positions may differ;
  unsupported custom tags remain rejected, and parser resource limits and other
  scalar edge cases may also differ.
- **Breaking:** Removed the old Java implementation and its API. Migrate to
  the Rust-backed JNI adapter using the [Java migration guide](java/README.md).
- Group Rust core, FFI and Rust language bindings into a root workspace with
  a shared lockfile and target directory; Go and Java native build paths change.
- Document the Rust-first architecture, language quickstarts, format
  limitations, scenario cookbook, version policy and release blockers.
- Add Python, Node, Java and Go bindings over the Rust engine, alongside C ABI.
- Provide core-owned values, deferred HOCON selection and optional JSON, TOML
  and YAML adapters. Earlier Rust APIs exposing parser values changed.

For detailed historical Rust changes see [the Rust changelog](rust/CHANGELOG.md).
No releases have been authorized by this document.
