# Root README draft outline for Q16

This is an outline only, not a replacement for the current root README. Q16
will write and verify the Rust-first README against the actual shipped state.

1. **Title and status:** dimensional configuration, Rust core, current maturity
   and supported formats; show badges only when backed by real CI/releases.
2. **Why and how:** dimensions, rank/merge/resolve, concise architecture
   diagram or link to [architecture](ARCHITECTURE.md).
3. **Getting started with Rust:** prerequisites, installation appropriate to
   actual release status, runnable load/select/get example and expected output.
4. **Formats and scenarios:** supported feature matrix and links to the six
   scenario cookbook examples, including precedence and unknown selectors.
5. **Language quickstarts:** Python, Node, Java and Go prerequisites, native
   build/loading, working examples and links to each binding's documentation.
6. **Migration:** old Java implementation, legacy status, Rust API changes and
   migration guide; no unapproved removal promise.
7. **Contributing and quality:** local build/test commands, conformance,
   platform support, contribution guide and security reporting as available.
8. **Project information:** architecture, changelog, version policy, license
   and release/publishing status.

Q16 must verify a fresh-clone quickstart and documentation links; do not
invent packages, commands, badges or published versions before they exist.
