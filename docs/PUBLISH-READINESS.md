# Publish readiness — not approved

No package has been published or authorized for publication by this work.

## Blocking decision: HOCON parser

The core has a path dependency on the modified
[`hocon-parser` fork](../rust/vendor/hocon-parser/FORK.md), with changes
needed for deferred behavior. A local path dependency without a registry
version cannot be published as a crates.io dependency. An owner must choose
and resource upstreaming, a maintained versioned fork, or another parser,
then verify licensing, provenance and differential semantics. Replacing it
without parity evidence is not release-ready. See [ADR 0004](adr/0004-hocon-parser.md).

## Metadata and distribution

| Package | Current state | Before release |
| --- | --- | --- |
| Rust core | `0.1.0`, description, Apache-2.0, repository, keywords, docs.rs all-features | Resolve parser; verify crate name/ownership and packaged docs with `cargo package` |
| C ABI | `0.1.0`, `publish = false`, Apache-2.0 | Decide ABI stability, platforms and distribution |
| Python | `0.1.0`, Python >=3.8, Apache-2.0; Rust wrapper `publish = false` | Package name/ownership, wheel matrix, metadata and native distribution |
| Node | `0.1.0`, `private = true`, Node >=18; Rust wrapper `publish = false` | License/repository metadata, name/ownership, binaries and platform matrix |
| Java | `0.1.0-SNAPSHOT`; JNI crate `publish = false` | Maven metadata, coordinates/ownership, native distribution and supported platforms |
| Go | source module, cgo requires local native library | Version/tag policy and native deployment |

Optional `serde_yaml` is deprecated upstream; review its maintenance risk.
The dependency audit is [here](../rust/DEPENDENCIES.md). Current CI is not a
full platform/binding/release matrix. Before any release, review dependency
and security audit, package contents, license notices, API/ABI policy, docs,
native artifacts, names and ownership, then obtain explicit owner approval.
Do not interpret a successful local build as publication readiness.

`cargo package --list --allow-dirty -p dimensional-config` lists the core
package's candidate contents; it does not prove the package can be built from
that archive or uploaded. The core's local path parser dependency is not
included in that candidate list and remains a blocker.
