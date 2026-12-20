# Publish readiness — not approved

No package has been published or authorized for publication by this work.

## HOCON parser decision

The owner chose to absorb the modified parser. The core now includes it as a
module, with attribution, restored tests, differential checks and a standalone
archive build; see [ADR 0004](adr/0004-hocon-parser.md). Name ownership and
actual publishing remain owner-gated.

## Metadata and distribution

| Package | Current state | Before release |
| --- | --- | --- |
| Rust core | `0.1.0`, description, Apache-2.0, repository, keywords, docs.rs all-features | Verify crate name/ownership and packaged docs |
| C ABI | `0.1.0`, `publish = false`, Apache-2.0 | Decide ABI stability, platforms and distribution |
| Python | `0.1.0`, Python >=3.8, Apache-2.0; Rust wrapper `publish = false` | Package name/ownership, wheel matrix, metadata and native distribution |
| Node | `0.1.0`, `private = true`, Node >=18; Rust wrapper `publish = false` | Name/ownership, binaries, packaged license and platform matrix |
| Java | `0.1.0-SNAPSHOT`; JNI crate `publish = false` | Maven metadata, coordinates/ownership, native distribution and supported platforms |
| Go | source module, cgo requires local native library | Version/tag policy and native deployment |

Optional `serde_yaml` is deprecated upstream; review its maintenance risk.
The dependency audit is [here](../rust/DEPENDENCIES.md). Current CI is not a
full platform/binding/release matrix. Before any release, review dependency
and security audit, package contents, license notices, API/ABI policy, docs,
native artifacts, names and ownership, then obtain explicit owner approval.
Do not interpret a successful local build as publication readiness.

The detailed [release checklist](release-checklist.md) records registry-specific
requirements, dry-run commands and remaining approvals.
