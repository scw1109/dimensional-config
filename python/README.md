# Python binding

The unpublished `dimensional_config` extension uses PyO3 and the existing Rust
HOCON implementation directly. It requires Python 3.8+, Rust, maturin and pytest.

## Binding choice

Rather than wrapping the Q11 C ABI, PyO3 calls the Rust API directly: this
lets the extension translate owned Rust values and errors into Python types
without an additional C handle, buffer and lifetime translation layer. It
shares the Rust selection implementation rather than reimplementing the rules;
the pytest suite exercises the shared six-scenario fixture, composition and
precedence, fallback, typed conversion, includes and substitution timing.
The tradeoff is tighter coupling to Rust API changes and a wheel that embeds
the Rust implementation, rather than using Q11's common C integration
boundary. Binary distribution, compatibility and the vendored parser
dependency still need decisions before publication; this direct route does not
establish a stable ABI or complete HOCON parity. See
[`ADR 0003`](../docs/adr/0003-bindings.md) and
[`ARCHITECTURE.md`](../docs/ARCHITECTURE.md).

## Build and test

From the repository root, for example:

```sh
python3 -m venv python/.venv
python/.venv/bin/pip install maturin pytest
VIRTUAL_ENV="$PWD/python/.venv" python/.venv/bin/maturin develop --manifest-path python/Cargo.toml
python/.venv/bin/pytest python/tests
python/.venv/bin/python python/examples/selection.py
python/.venv/bin/maturin build --manifest-path python/Cargo.toml --out python/target/wheels
cargo test --manifest-path rust/Cargo.toml
cargo clippy --manifest-path rust/Cargo.toml --all-targets -- -D warnings
cargo clippy --manifest-path python/Cargo.toml --all-targets -- -D warnings
```

`load(path)` accepts a filesystem path and supports relative HOCON includes;
`loads(text)` parses a string. Both resolve substitutions before selection by
default. Pass `unresolved=True` to resolve after selection instead. A selector
is independent and reusable; `set(key, value)` replaces the value and returns
the selector. `get_config()` returns a snapshot with `has`, `get_string`,
`get_int` (signed 64-bit), `get_float`, `get_bool`, `get_list`, `get_config`
and `to_dict`. Nested paths use the Rust API's dot/quoted-key syntax. Values
are converted recursively to Python types. Load, resolution, missing-path and
type errors raise `ValueError`; Python argument errors raise `TypeError`.
`to_dict()` resolves first and raises on unresolved substitutions rather than
silently omitting them. See `rust/README.md` for selector precedence,
unknown-value behavior and HOCON compatibility limitations.
