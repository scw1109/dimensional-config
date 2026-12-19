# ADR 0005: Rust-first repository and Java legacy

**Status:** Direction accepted; layout and removal pending.

Keep this documentation at root because it covers the whole project. Q14
introduces a JNI-backed Java adapter and migration guide, and moves the old
Java implementation to `legacy/` with a deprecation note. Preserve history and
document build and native loading on each supported OS. Removal is an owner
decision, not implied by moving the code.

Q16 finalizes a Rust-first workspace layout for core, formats, FFI and bindings,
root documentation, changelog and release readiness. Exact paths, package
boundaries and compatibility policy remain design work; no file moves are
performed by Q7. Keeping the existing Java-first root indefinitely conflicts
with the mission, while immediate deletion would break migration and discard
the reference implementation before the owner approves removal.
