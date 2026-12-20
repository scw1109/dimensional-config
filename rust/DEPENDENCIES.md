# Rust dependency audit

Scope: `Cargo.lock` as of this change, including optional features and
host/build/proc-macro dependencies, as listed by
`cargo metadata --locked --all-features --format-version 1`. Licenses below
are the package metadata's SPDX expressions, not a legal opinion. Re-audit
when updating the lockfile.

| Package | Version | License |
| --- | --- | --- |
| hocon-parser (test-only differential baseline) | 1.14.4 | Apache-2.0 |
| equivalent | 1.0.3 | Apache-2.0 OR MIT |
| foldhash | 0.2.0 | Zlib |
| hashbrown | 0.17.2 | MIT OR Apache-2.0 |
| indexmap | 2.15.0 | Apache-2.0 OR MIT |
| itoa | 1.0.19 | MIT OR Apache-2.0 |
| memchr | 2.8.4 | Unlicense OR MIT |
| proc-macro2 | 1.0.107 | MIT OR Apache-2.0 |
| quote | 1.0.47 | MIT OR Apache-2.0 |
| ryu | 1.0.23 | Apache-2.0 OR BSL-1.0 |
| serde | 1.0.230 | MIT OR Apache-2.0 |
| serde_core | 1.0.230 | MIT OR Apache-2.0 |
| serde_derive | 1.0.230 | MIT OR Apache-2.0 |
| serde_json | 1.0.157 | MIT OR Apache-2.0 |
| serde_spanned | 0.6.9 | MIT OR Apache-2.0 |
| serde_yaml | 0.9.34+deprecated | MIT OR Apache-2.0 |
| syn | 3.0.10 | MIT OR Apache-2.0 |
| toml | 0.8.23 | MIT OR Apache-2.0 |
| toml_datetime | 0.6.11 | MIT OR Apache-2.0 |
| toml_edit | 0.22.27 | MIT OR Apache-2.0 |
| toml_write | 0.1.2 | MIT OR Apache-2.0 |
| unicode-ident | 1.0.27 | (MIT OR Apache-2.0) AND Unicode-3.0 |
| unsafe-libyaml | 0.2.11 | MIT |
| winnow | 0.7.15 | MIT |
| zmij | 1.0.23 | MIT |

The resolved package sources were checked for C/C++/assembly source files and
Cargo build scripts. No native source files were found. Build scripts in
proc-macro2, quote, serde, serde_core, serde_json and zmij configure Rust,
generate Rust source, or probe `rustc`; they do not compile a native library.
`unsafe-libyaml`, despite its name, is a Rust translation of libyaml rather
than a link to the C library; it uses unsafe Rust. `serde_yaml` is marked
deprecated by its maintainer, which is a maintenance risk, and is optional.
This audit establishes the implementation language and records declared
licenses; it does not establish the absence of unsafe Rust or vulnerabilities.
