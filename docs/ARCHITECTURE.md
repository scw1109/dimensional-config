# Rust-core architecture (target, not current implementation)

This document lives at the repository root because the target spans Rust,
native interfaces, language packages and the Java migration, not just `rust/`.
It describes the phase-2 destination of [mission #5](https://github.com/scw1109/questboard/issues/5);
the existing implementation is the HOCON-based crate in `rust/`, alongside
the Java implementation at the root. In particular, the current Rust public
API exposes a vendored parser type; the IR and other adapters below are planned.
See [the existing semantics specification](../rust/SPEC.md) for compatibility
details and [the roadmap](ROADMAP.md) for sequencing and decisions still open.

## System

```mermaid
flowchart TD
    Files["HOCON / TOML / YAML / JSON"] --> Adapters["Format adapters"]
    Adapters --> IR["Core-owned value tree and unresolved representation"]
    IR --> Engine["Dimension engine: define, rank, match, merge, resolve"]
    Engine --> Rust["Rust API"]
    Engine --> ABI["C ABI"]
    Engine --> Wasm["WASM (later)"]
    ABI --> Python["Python (PyO3)"]
    ABI --> Node["Node (napi-rs)"]
    ABI --> Java["Java (JNI)"]
    ABI --> Go["Go (cgo)"]
```

ASCII fallback:

```text
HOCON / TOML / YAML / JSON
             |
       format adapters
             |
    core-owned IR + unresolved representation
             |
    dimension engine: define -> rank -> match -> merge -> resolve
          /             |                \
      Rust API         C ABI           WASM (later)
                    /   |   |   \
                 Python Node Java Go
```

Arrows are target interface boundaries, not evidence of existing packages.
PyO3 and napi-rs may provide direct Rust integrations; using the C ABI is the
baseline, and any direct route needs the explicit Q12/Q13 design justification
and equivalent conformance. WASM is deferred, not a phase-2 deliverable.

## Core IR and adapters

Q8 introduces core-owned null, boolean, number, string, array and ordered-key
object values, path operations and typed accessors (`get_string`, `get_i64`,
`get_f64`, `get_bool`, `get_config`). Public signatures must not expose
`hocon-parser` types. Numeric conversion, ordering and errors need explicit
tests. The adapter abstraction parses strings and files into the core's
representation; the HOCON adapter encapsulates the current parser.

The value tree alone cannot represent every HOCON operation: includes,
concatenation and unresolved or optional substitutions must survive until their
appropriate resolution stage. Q8 must design an internal unresolved form or
equivalent without leaking parser types, and preserve the tested semantics in
`rust/SPEC.md`, rather than prematurely resolving. Q9 adds TOML, YAML and JSON
adapters, feature-gated with HOCON default and the others optional. Errors
should identify format and source position when available. Document quoted
`"dimension:..."` keys and define any non-common format features or lossy
number conversions explicitly rather than promising full HOCON equivalence.

## Dimension engine

Load definitions and discover dimension blocks, retaining the stripped base.
Index and match selectors, apply matching overlays in rank order, then resolve
substitutions against the merged result. Preserve existing behavior and its
limits per `rust/SPEC.md`: rank is a weighted sum, not always simply a count
of constraints; an unknown selected value currently acts unset; equal-rank
precedence is not a documented deterministic contract. Q10 must explicitly
test and document the chosen equal-rank and unknown/unset contract; changing
compatibility requires a deliberate decision, not an implicit redesign here.
No-dimension inputs, includes, nested blocks and substitution timing also
need regression coverage.

## C ABI and language adapters

Q11 defines a versioned, documented C interface: opaque handles; load string
or file with a format enum; selector set; string, i64, f64 and bool getters;
error code and message; and matching free functions. Specify who owns each
handle and buffer, validity and lifetimes, nullability, encoding, thread
safety, and error-message lifetime in the header and safety documentation.
Every exported boundary must prevent Rust panics from unwinding into C.
Generate and check in the header, compare exports, and compile and run a C
smoke test. These are requirements, not an already-stable ABI.

Q12–Q15 provide Python, Node, Java and Go adapters. They translate native
errors and values without reimplementing selection rules, manage resource
lifetimes and test the shared scenarios. JNI and cgo consume the ABI; PyO3
and napi-rs integration choices are subject to the decision above. Java's old
implementation is moved to `legacy/` by Q14, with migration guidance; removal
requires an owner decision. See [binding ADR](adr/0003-bindings.md) and
[restructure ADR](adr/0005-restructure.md).

## Conformance strategy

Maintain shared, versioned input/selector/expected-result fixtures for the
common format subset, with format-specific tests for features such as HOCON
includes and substitutions. Q9 compares four formats; Q10 covers environment,
cluster, locale, tenant, canary and bucket individually and in combination,
including rank, ties, unknown/unset selectors and examples. Each binding runs
equivalent fixtures against the same core, comparing values, typed access and
documented errors; language-specific ownership and conversion tests complement
them. Existing Java-derived Rust fixtures and `rust/SPEC.md` guard parity,
including nested and missing-reference cases. Do not infer parity from a
diagram: capture executed commands and results per quest. Q17 adds fuzzing,
properties, benchmarks, platform CI, coverage and dependency audits.

## Decisions

1. [Pure Rust core](adr/0001-rust-core.md)
2. [Format set](adr/0002-formats.md)
3. [Binding strategy](adr/0003-bindings.md)
4. [HOCON parser endgame](adr/0004-hocon-parser.md)
5. [Repository restructure and Java legacy](adr/0005-restructure.md)
