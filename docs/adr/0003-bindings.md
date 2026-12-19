# ADR 0003: C ABI first, language adapters thereafter

**Status:** Direction accepted; exact implementation pending Q11–Q15.

Define the C ABI and its ownership, error and panic boundaries first (Q11),
then deliver Python (PyO3/maturin), Node (napi-rs), Java (JNI) and Go (cgo).
WASM is later and has no promised schedule. A common native interface reduces
duplicated semantics and provides a stable integration point once specified.

JNI and cgo target the C ABI. PyO3 and napi-rs can instead call the Rust core
directly where justified: Q12 expressly permits Q8 as a dependency in that
case, rather than Q11; record the tradeoff and prove the same conformance.
The baseline roadmap retains the Q11 dependency. Direct per-language
reimplementations are rejected because semantics would drift. Packaging,
binary distribution and compatibility costs remain to be resolved before any
publication.
