# ADR 0004: Vendored HOCON parser endgame

**Status:** Superseded by owner decision 2026-12-20: absorb the fork into the
core crate. See [release checklist](../release-checklist.md). The following
records the original decision context.

At the time, `rust/Cargo.toml` used `vendor/hocon-parser` by path. It
supports the current implementation but the vendored fork blocks publication;
the historical evaluation and semantic risks are in `rust/SPEC.md`. Q8 must
hide its types and preserve unresolved selection behavior regardless of the
eventual parser choice.

Evaluate in order: upstream the needed changes and use a released upstream
version; maintain a clearly owned, versioned fork with compatible licensing and
release process if upstream cannot accept them; or own a parser only if the
first two cannot meet the contract and maintenance is funded. An own subset
risks includes, concatenation and substitutions; changing parsers without
parity evidence is rejected. Compare licenses, support, provenance, security,
API needs and differential fixtures before choosing. Q16 executes the selected
endgame or records the blocker in its readiness report. No publication is
authorized by this ADR.
