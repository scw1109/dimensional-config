# Scenario cookbook

The shared [fixture](../rust/tests/fixtures/scenarios/all.conf) illustrates
environment, cluster, locale, tenant, canary and bucket dimensions.

```sh
cargo run --locked --example environment
cargo run --locked --example cluster
cargo run --locked --example locale
cargo run --locked --example tenant
cargo run --locked --example canary
cargo run --locked --example bucket
```

Each example uses the same input and selects a different dimension. To combine
dimensions, chain calls such as `.set("environment", "prod").set("cluster",
"us-west-1")`; see the [Python example](../python/examples/selection.py).
Matching blocks compose, and higher weighted rank wins conflicting leaves.
Do not rely on tie ordering. Unknown values silently act unset: validate
externally if fallback is unsafe. Full ranking rules and other edge cases are
documented in [Rust selection](../rust/README.md#selection-and-precedence-contract).
When a HOCON substitution must see selected overrides, use the deferred
constructors; check each binding's loading semantics before relying on that.
