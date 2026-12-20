# Rust coverage

The Rust workflow measures the `dimensional-config` crate with all optional
formats enabled, and fails below 85% line coverage. The gate is a floor, not
the Q17 baseline of 89.26% lines and 85.42% regions. Q17 excluded the then
vendored HOCON parser; after that parser was moved into this crate, it is
included in the total, while the separately built language adapters are not.

The [published coverage report and badge data](https://scw1109.github.io/dimensional-config/)
come from the most recent successfully deployed coverage job on a `master` push. The page
names the measured commit and workflow run. The badge displays line coverage
from that report; it can lag the current default branch if the workflow is
not triggered or a later coverage run fails. It is unavailable until the
first deployment. Pull request and non-default-branch results cannot publish.
GitHub Pages has been enabled using the Actions build source; deployment
requires a successful default-branch run of this workflow, and GitHub Pages
environment protection rules must permit that deployment.

For each run, download the `rust-coverage` artifact from the
[Rust workflow runs](https://github.com/scw1109/dimensional-config/actions/workflows/rust.yml).
It contains `lcov.info` and an HTML report at `coverage/html/index.html`.
Artifacts are associated with individual runs and expire under GitHub's
retention policy; a run must succeed before its artifact can substantiate a
particular revision. To reproduce locally from the repository root:

```sh
cargo llvm-cov --locked --manifest-path rust/Cargo.toml --all-features --fail-under-lines 85 --lcov --output-path lcov.info
cargo llvm-cov report --manifest-path rust/Cargo.toml --summary-only
cargo llvm-cov report --manifest-path rust/Cargo.toml --html --output-dir coverage
```

Before the parser was moved into this crate, the local run measured 91.71%
lines and 88.11% regions. On the current expanded codebase, the same
all-features command measured 74.60% lines and 78.01% regions, below the gate
and Q17 baseline. These are local results, not a claim about CI.

## Deliberately uncovered code

`core/formats.rs` contains an `unreachable!` arm after a deserializer that
always rejects a second YAML document: covering the arm would require breaking
that deserializer's contract. Some serde visitor methods are selected by the
upstream deserializer according to input representation; forcing a particular
unselected dispatch is not useful as an end-to-end format test. Remaining
uncovered lines are not automatically classified as deliberate: consult the
per-line report and add tests as feasible.
