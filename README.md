# Dimensional Config

[![Rust CI](https://github.com/scw1109/dimensional-config/actions/workflows/rust.yml/badge.svg)](https://github.com/scw1109/dimensional-config/actions/workflows/rust.yml)
[![Java CI](https://github.com/scw1109/dimensional-config/actions/workflows/java.yml/badge.svg)](https://github.com/scw1109/dimensional-config/actions/workflows/java.yml)
[![Rust line coverage](https://img.shields.io/endpoint?url=https%3A%2F%2Fscw1109.github.io%2Fdimensional-config%2Fbadge.json)](https://scw1109.github.io/dimensional-config/)
[![License: Apache-2.0](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](LICENSE-2.0.txt)

Coverage shows the latest successfully published default-branch measurement,
not necessarily the current commit; it is unavailable until the first deployment.

Configuration varying by environment × cluster × locale × tenant × canary ×
bucket quickly becomes a file per combination or a tangle of conditionals.
Dimensional Config declares dimensions once and merges matching ranked blocks
onto a base configuration. Its Rust engine has bindings for several languages.

## See it work

This HOCON configuration declares an `env` dimension, a default greeting and a
production override. Selecting `env=prod` resolves `greeting` to `welcome`.

```hocon
dimensions {
    dimension-keys = [env]
    available-dimensions { env = [dev, prod] }
}
greeting = hello
"dimension:env=prod" { greeting = welcome }
```

In Rust, passing that same text to the loader and selecting production looks
like this (the complete example is tested as a Rust doctest):

```rust
use dimensional_config::DimensionalConfig;

let config = DimensionalConfig::from_string(r#"
    dimensions {
        dimension-keys = [env]
        available-dimensions { env = [dev, prod] }
    }
    greeting = hello
    "dimension:env=prod" { greeting = welcome }
"#)?;
let selected = config.selector().set("env", "prod").get_config()?;
assert_eq!(selected.get_string("greeting")?, "welcome");
# Ok::<(), Box<dyn std::error::Error>>(())
```

The same configuration and selection in Node.js:

```javascript
const { DimensionalConfig } = require('./'); // from rust/node
const config = DimensionalConfig.fromString(`
dimensions {
    dimension-keys = [env]
    available-dimensions { env = [dev, prod] }
}
greeting = hello
"dimension:env=prod" { greeting = welcome }
`);
const selector = config.selector();
selector.set('env', 'prod');
console.log(selector.getConfig().getString('greeting')); // welcome
```

Matching blocks compose over the base; higher ranks win on conflicting leaves.
Equal-rank conflicts have no guaranteed winner. Unknown selector values act as
unset, so validate them externally when fallback is undesirable. See the
[selection contract](rust/README.md#selection-and-precedence-contract).

## Get started

The libraries are **not published**: clone the repository and build from
source. Rust requires Cargo and a native build toolchain; the Node example also
requires Node.js 18 or newer. Network access is needed for build dependencies.

```sh
git clone https://github.com/scw1109/dimensional-config.git
cd dimensional-config
cargo test --locked -p dimensional-config --doc
cd rust/node
npm run build
```

The Rust doctest checks the example above. Run the Node snippet from `rust/node`
after the build. To use Rust from another local project, add
`dimensional-config = { path = "/path/to/dimensional-config/rust" }` to its
Cargo manifest; replace the path with your checkout. See the complete
[Rust](rust/README.md), [Node.js](rust/node/README.md),
[Python](python/README.md), [Java adapter and migration guide](java/README.md)
and [Go](go/README.md)
quickstarts, and the [C ABI](rust/ffi/README.md).

## Where it helps

- **Multi-region SaaS — environment, cluster:** keep defaults shared while
  selecting region-specific endpoints and production settings. One selector
  composes both instead of copying every environment/region file.
- **Tenant overrides — environment, tenant:** layer a customer's settings over
  environment defaults. Unrelated base settings remain available.
- **Canary rollout — environment, canary:** select an explicitly assigned
  rollout cohort to enable a different setting. Cohort assignment is yours.
- **Locale variants — locale, tenant:** compose language-specific text or
  formatting settings with a tenant's configuration.
- **Feature flags without a flag service — tenant, bucket:** choose static
  feature settings for preassigned cohorts. This library does not assign
  buckets, provide live flag management, or replace a flag service's controls.

## Alternatives

| Approach | What it does not provide by itself |
| --- | --- |
| Plain environment variables | Structured, ranked multi-dimension overlays; applications must compose values themselves. |
| Per-environment files | Composition across independent dimensions without duplicated combinations or extra merge logic. |
| Typesafe Config alone | Dimension-aware matching and ranking; HOCON itself supplies configuration syntax and merging, not this selector. |
| Flag services | General local configuration overlays are not necessarily their focus; services often add remote management and targeting that this project does not. |

## Architecture and formats

```mermaid
flowchart LR
    Formats[HOCON / JSON / TOML / YAML] --> Core[Rust parsing and selection core]
    Core --> Rust[Rust API]
    Core --> Direct[Python / Node / Java bindings]
    Core --> C[C ABI] --> Go[Go binding]
```

| Format | Availability | Notes |
| --- | --- | --- |
| HOCON | Default | Includes and substitutions; eager and deferred resolution differ. |
| JSON, TOML, YAML | Optional Rust features | Resolved values; no HOCON includes or substitutions. |

The optional `yaml` feature requires Rust 1.89 or newer.

Python currently exposes HOCON only. See the full [format matrix](docs/FORMATS.md),
[architecture](docs/ARCHITECTURE.md), and [scenario cookbook](docs/COOKBOOK.md).

## Project status

This is unpublished software; no crates.io or docs.rs release badge is claimed.
The coverage badge links to the published report when available.
See the [roadmap](docs/ROADMAP.md), [publish readiness and blockers](docs/PUBLISH-READINESS.md),
[changelog](CHANGELOG.md), and [version policy](docs/SEMVER.md). Contributions
are welcome: see [contributing](CONTRIBUTING.md) and our
[code of conduct](CODE_OF_CONDUCT.md). Read the [security policy](SECURITY.md)
for private reporting. Use the [bug and feature templates](.github/ISSUE_TEMPLATE)
and [pull request template](.github/PULL_REQUEST_TEMPLATE.md) when contributing.
Dependency updates are configured in [Dependabot](.github/dependabot.yml).
Licensed under
[Apache 2.0](LICENSE-2.0.txt). No publication is authorized.
