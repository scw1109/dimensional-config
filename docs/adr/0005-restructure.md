# ADR 0005: Rust-first repository and Java legacy

**Status:** Workspace layout implemented; the old Java implementation has been removed in Q18.

Keep this documentation at root because it covers the whole project. Q14
introduced a JNI-backed Java adapter and migration guide and moved the old
Java implementation aside. Q18 removes that implementation following owner
direction; its history remains in Git. Document build and native loading on
each supported OS.

The root Cargo workspace groups the existing core, FFI and Rust-based bindings.
Formats remain modules of the core crate rather than separate packages; Go
remains a separate module. Root documentation explains these boundaries.
Retaining paths avoids disrupting language package conventions. See the
[architecture](../ARCHITECTURE.md) and [semver policy](../SEMVER.md).
