# Rust coverage

The Rust workflow measures the `dimensional-config` crate with all optional
formats enabled, including the absorbed HOCON parser. It fails below **74%
lines or 77.5% regions**. These floors are ratchets on the expanded scope, not
claims about the old scope. Separately built language adapters are not included.

The [published coverage report and badge data](https://scw1109.github.io/dimensional-config/)
come from the most recent successfully deployed coverage job on a `master` push. The page
names the measured commit and workflow run. The badge displays line coverage
from that report; it can lag the current default branch if the workflow is
not triggered or a later coverage run fails. It is unavailable until the
first deployment. Pull request and non-default-branch results cannot publish.
The badge measures lines, not the overall CI status or region coverage.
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
cargo llvm-cov --locked --manifest-path rust/Cargo.toml --all-features --fail-under-lines 74 --fail-under-regions 77.5 --lcov --output-path lcov.info
cargo llvm-cov report --manifest-path rust/Cargo.toml --summary-only
cargo llvm-cov report --manifest-path rust/Cargo.toml --html --output-dir coverage
```

## Baseline and scope change

Q17 measured **89.26% lines / 85.42% regions over 2,291 lines**, excluding
the then-vendored parser. Q21 absorbed that parser into the crate, initially
expanding the measured scope to 11,280 lines. A subsequent YAML parser change
reduced the current scope to 11,273 lines. The new local expanded-scope
baseline is **74.81% lines / 78.22% regions** (8,433/11,273 lines and
10,003/12,788 regions), not directly comparable to Q17. The two CI floors
are less than one percentage point below the corresponding unrounded results.
These are local results, not a claim about CI.

The same unfiltered report permits this informational breakdown; neither
group is omitted from the total or from the gate:

| Code in the crate | Lines | Regions |
| --- | --- | --- |
| Pre-existing core (`rust/src/core*` and `rust/src/lib.rs`) | 2,105/2,286 (92.08%) | 2,268/2,560 (88.59%) |
| Absorbed parser (`rust/src/hocon/`) | 6,328/8,987 (70.41%) | 7,735/10,228 (75.63%) |

## Deliberately uncovered code

The parser remains included in all totals. Its internal coverage expansion is
deliberately deferred to a separate parser-quality effort, rather than
declaring those branches impossible or suppressing them from the report.
The largest remaining groups in this measurement are:

- `hocon/serde.rs` (628 uncovered lines) and
  `hocon/serde/unit_helpers.rs` (192): deserialization paths and unit
  helper variants are parser-internal functionality, beyond this quest's
  binding-facing corpus.
- `hocon/parser.rs` (335) and `hocon/resolver/substitution_resolver.rs`
  (218): grammar and substitution edge cases warrant dedicated parser
  compatibility tests, rather than assumptions in a binding test suite.
- `hocon/adapters/json5.rs` (189), `hocon/config.rs` (186),
  `hocon/mod.rs` (133), and `hocon/resolver/include_loader.rs` (125):
  adapter, parser API and include-loader branches exceed the selected
  binding-facing error tests; they remain visible in the full report.

The remaining uncovered core lines are not automatically classified as
deliberate. Consult the per-line report and add tests as feasible.
