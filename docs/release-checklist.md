# Release decision brief and dry-run checklist

No upload is authorized by this document. Registry names, scope, publication
order and the initial version/tag require owner approval before release. A
404 name lookup is a point-in-time observation, not a reservation.

| Registry | Proposed identity | Evidence and remaining decisions/blockers |
| --- | --- | --- |
| crates.io | `dimensional-config` | 2026-12-20 API lookup returned HTTP 403, so availability is **unknown**. Owner must check/claim the name and approve upload. The Apache-2.0 upstream parser is now part of this package, not a path dependency; `rust/HOCON-NOTICE.md` and `rust/HOCON-LICENSE` ship with it. |
| PyPI | `dimensional-config` | 2026-12-20 JSON lookup returned 404. Owner must approve/claim the name, configure trusted publishing and approve upload. CI wheels are artifacts only, not evidence of a complete distributable target matrix. |
| npm | `dimensional-config-node` (current private metadata) | 2026-12-20 registry lookup returned 404. Owner must approve/claim name and scope, establish package access, complete metadata and explicitly remove `private` only when release-ready. Current installation compiles locally; prebuilt binaries, packaging, platform support and installation tests are not yet implemented. |
| Maven Central | `com.github.scw1109:dimensional-config-jni` (current POM), version `0.1.0` proposed | Owner must verify namespace control and approve coordinates and release. Provision Central Portal publisher/account and namespace, token credentials and GPG signing key; configure signed POM and artifacts, sources and Javadoc jars, required project/license/developer/SCM metadata, reproducible staging/validation and native library distribution. The current SNAPSHOT POM is not release-ready. |
| Go | `github.com/scw1109/dimensional-config/go` | This is a submodule: Go module tags must be `go/v0.1.0`, not a repository-root `v0.1.0`; versions v2+ additionally require `/v2` module path and `go/v2.x.y` tags. Owner decides whether and when to create the first tag; tags publish through the Go proxy and must not be moved. |

The parser was integrated into `rust/src/hocon` instead of a separate crate:
the single crate can be packaged and built without first publishing a parser
dependency. See attribution and modification history in `rust/HOCON-NOTICE.md`.
`hocon-parser` remains a pinned **test-only** upstream differential baseline.
Selected upstream parser tests were restored; tests depending on upstream
external conformance sidecars not shipped in the published archive have not
been restored. Fork-specific regression suites and a captured pre-absorption
baseline supplement them.

## Dry-run procedure

1. On a clean exact release candidate, run
   `cargo test --locked --manifest-path rust/Cargo.toml --all-features` and
   `cargo clippy --locked --manifest-path rust/Cargo.toml --all-features --all-targets -- -D warnings`.
2. Run `cargo package --locked --manifest-path rust/Cargo.toml`; extract
   `target/package/dimensional-config-<version>.crate` outside the workspace
   and run `cargo build --locked --all-features --manifest-path <extracted>/Cargo.toml`.
   Verify license and notice are in the archive. This does not upload.
3. Build wheels using `maturin build --release --locked --manifest-path
   python/Cargo.toml --out dist`; install each wheel in a clean environment and
   exercise Python tests. `.github/workflows/python-wheels.yml` builds CPython
   3.8 and 3.12 on Linux, macOS and Windows and retains CI artifacts only.
   Check wheel tags, architectures and portability; Linux host-built wheels
   are not a substitute for an audited manylinux/musllinux matrix. Before
   release add and validate supported CPython versions, macOS Intel/ARM,
   Windows x64/ARM and Linux x64/ARM as the owner support policy requires.
4. For npm, plan prebuilds for Linux x64/ARM64 (glibc and musl), macOS
   x64/ARM64 and Windows x64/ARM64 on supported Node versions. Add artifact
   provenance, native ABI compatibility, checksums, install/fallback behavior
   and clean-machine smoke tests, then inspect `npm pack --dry-run`. The
   current dry-run tarball lacks the sibling Rust core and workspace needed
   by `build.js`, and contains no packaged license; it is not installable as a
   standalone source package. Do not claim these prebuilds exist yet.
5. Complete Maven Central requirements above; validate a staged signed bundle
   without publishing. Run Go tests and verify submodule tag and proxy policy.

## Proposed gated release order

1. Owner approves identities, supported matrix, versions, release notes and
   explicit authorization for each registry. Resolve all blockers above and
   verify clean source, tests, security/license review and artifact provenance.
2. Bump Rust, Python, npm, Maven and binding versions consistently; update
   `Cargo.lock`, `CHANGELOG.md`, compatibility notes and generated artifacts.
   Create and review the release candidate commit and rerun all dry-runs.
3. After separate owner authorization, publish Rust first, then Python, npm,
   Maven and Go; verify each registry's artifact and installation before
   continuing. This is a proposed order, not permission to publish.
4. Only after verification and authorization create immutable Go submodule tag
   and GitHub release/tag, using the approved version and exact release commit.
   Record checksums, provenance, registry URLs and rollback/yank procedures.

## GitHub release notes template

```markdown
## Highlights
- ...
## Compatibility and migration
- ...
## Packages and supported platforms
- Rust: ...
- Python: ...
- Node: ...
- Maven: ...
- Go: ...
## Known limitations
- ...
## Verification
- Commit: ...
- Checksums/provenance: ...
## Contributors and attribution
- ...
```
