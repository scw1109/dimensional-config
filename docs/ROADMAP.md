# Phase 2 roadmap and traceability

Plan and dependencies reflect [mission #5](https://github.com/scw1109/questboard/issues/5)
and its quests as currently written; they may change before promotion. Q7 is
this architecture and decision set; all layers below refer to
[architecture](ARCHITECTURE.md) and its linked ADRs.

| Quest | Dependency | Layer / ADR | Deliverables and evidence |
| --- | --- | --- | --- |
| [Q7 #12](https://github.com/scw1109/questboard/issues/12) | Phase 1 | All; ADR 0001–0005 | Architecture, diagrams, decisions, roadmap and README outline; independent Agrias exact-head review and Tifa product gate. |
| [Q8 #13](https://github.com/scw1109/questboard/issues/13) | Q7 | IR, adapter, engine; 0001, 0004 | Owned ordered value tree, typed API, HOCON abstraction, preserved resolution, migration notes and existing tests. |
| [Q9 #14](https://github.com/scw1109/questboard/issues/14) | Q8 | Adapters and conformance; 0002 | TOML/YAML/JSON, feature builds, four-format fixtures, syntax and license audit. |
| [Q10 #15](https://github.com/scw1109/questboard/issues/15) | Q9 | Engine and conformance | Six scenarios and examples, composition, rank, equal rank and unknown/unset contract. |
| [Q11 #16](https://github.com/scw1109/questboard/issues/16) | Q10 | C ABI; 0003 | Handles, getters, errors, ownership, no unwinding, generated header, export evidence and C smoke test. |
| [Q12 #17](https://github.com/scw1109/questboard/issues/17) | Q11, or Q8 if direct PyO3 justified | Python binding; 0003 | PyO3/maturin, pytest, example and local wheel; no publish. |
| [Q13 #18](https://github.com/scw1109/questboard/issues/18) | Q11 | Node binding; 0003 | napi-rs, tests, example and native build; no publish. |
| [Q14 #19](https://github.com/scw1109/questboard/issues/19) | Q11 | Java binding and legacy; 0001, 0003, 0005 | JNI, tests, migration guide, legacy move and evidence no Java dependency in core. |
| [Q15 #20](https://github.com/scw1109/questboard/issues/20) | Q11 | Go binding; 0003 | cgo, tests, example and build guide. |
| [Q16 #21](https://github.com/scw1109/questboard/issues/21) | Q12–Q15 | Workspace and release readiness; 0004, 0005 | Rust-first restructure, docs, changelog, fresh-clone quickstart, links and publish-readiness report; no publish. |
| [Q17 #22](https://github.com/scw1109/questboard/issues/22) | Q16 | All layers and conformance | Fuzz duration, properties, benchmarks, Linux/macOS/Windows CI, coverage and audited dependencies or waivers. |

## Risks and decisions

| Risk | Mitigation / owner |
| --- | --- |
| Vendored parser prevents publishing; replacement may break unresolved HOCON semantics. | ADR 0004: compare upstream/fork/own, parity and licenses; Q16 reports blocker if unresolved. |
| Existing API exposes vendor types; changing it breaks users. | Q8 owns types and migration notes; owner decides release and compatibility policy. |
| Cross-format type, ordering and syntax differences cause silent divergence. | Q9 defines common subset and tests format-specific behavior and errors. |
| Unknown selectors act unset; equal-rank order is not guaranteed. | Q10 documents and tests contract, escalating any proposed behavior change. |
| Native ownership, panic handling, packaging and OS loading introduce safety and distribution failures. | Q11 safety contract and C smoke; each binding tests lifetimes and errors; Q17 platform CI. |
| Java migration can disrupt existing consumers. | Q14 guide and legacy retention; owner controls removal, Q16 verifies quickstarts. |

Open questions for owner and Tifa:

1. Confirm language priority and whether Python or Node direct Rust bindings
   justify departing from the C ABI baseline and dependency sequence.
2. Which registries, package names, supported platforms and release timing are
   desired? Publishing to crates.io, PyPI, npm, Maven or other targets requires
   an explicit owner decision; readiness is not permission to publish.
3. What compatibility policy and deprecation window should govern the Rust API
   break and Java legacy removal? Who owns the HOCON parser endgame?
4. Should unknown selectors or equal-rank precedence ever change from the
   existing baseline, and what migration would be acceptable?

Each quest needs its own evidence and signed Agrias review for the exact head;
Tifa's product review is required before Q7 merges. No quest is promoted,
published, merged or closed by this document.
