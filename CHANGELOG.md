# Changelog

## Unreleased

- The YAML adapter uses serde-saphyr rather than serde_yaml and requires Rust
  1.89 when the `yaml` feature is enabled. Explicit `!!timestamp` values,
  previously returned as strings, now produce an error; quote the value without
  the tag to retain a string. Diagnostics and exact source positions may differ;
  unsupported custom tags remain rejected, and parser resource limits and other
  scalar edge cases may also differ.
- **YAML behavior changes:** Overflowing implicit floats such as `1e999`, once
  strings, now become infinite numbers; overflowing `!!float` values, once
  errors, also become infinite numbers. Quote an untagged value to retain the
  string. Explicit `!!set`, `!!omap`, `!!pairs`, `!!value`, and `!!merge`
  values that were previously accepted can now be rejected, as can `!!map`
  and `!!seq` when applied to the wrong collection kind. The non-specific
  `!` tag on scalar, sequence, or mapping values is now accepted rather than
  rejected, and empty or omitted `!!null` values now become null rather than
  errors. An alias used directly as an implicit mapping key (for example
  `*key: value`) now causes a parse error; spell out the key instead.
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
