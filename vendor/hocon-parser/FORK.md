# Local fork of hocon-parser

This directory contains a modified copy of `hocon-parser` 1.14.4 from
[the published crate](https://docs.rs/crate/hocon-parser/1.14.4), whose upstream
repository is <https://github.com/o3co/rs.hocon>. The upstream source, manifest,
and README were copied from the published crate; tests, examples, documentation,
and benchmarks are not included in this copy.

The local code changes in `src/config.rs` add `Config::without_segments` and
`Config::copy_segments_to` to remove and copy literal paths while retaining
unresolved values and their history. Copying replaces non-object destination
ancestors when creating a nested path. See [`rust/LOAD-NOTES.md`](../../rust/LOAD-NOTES.md) for the rationale
and limitations.

The fork also exposes a hidden deferred-tree snapshot and placeholder
construction/access methods for lossless conversion into the crate-owned
experimental deferred IR. Resolution still delegates to the parser resolver.
The fork exposes its properties parser as a hidden adapter hook for the
experimental owned HOCON include builder.

The upstream Apache License 2.0 is retained unchanged in `LICENSE`.
