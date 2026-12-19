# ADR 0005: Rust-first repository and Java legacy

**Status:** Workspace layout implemented; legacy removal remains an owner decision.

Keep this documentation at root because it covers the whole project. Q14
introduces a JNI-backed Java adapter and migration guide, and moves the old
Java implementation to `legacy/` with a deprecation note. Preserve history and
document build and native loading on each supported OS. Removal is an owner
decision, not implied by moving the code.

The root Cargo workspace groups the existing core, FFI and Rust-based bindings.
Formats remain modules of the core crate rather than separate packages; Go
remains a separate module. Root documentation explains these boundaries.
Retaining paths avoids disrupting language package conventions. See the
[architecture](../ARCHITECTURE.md) and [semver policy](../SEMVER.md).
