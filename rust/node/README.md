# Node binding (napi-rs)

Requires Rust/Cargo and Node.js 18 or newer. From this directory run:

```sh
npm run build
npm test
npm run example
```

The build creates a local native addon; it does not publish anything. The addon uses the Rust core directly, matching the C ABI's eager format adapters. `DimensionalConfig.fromString(input, format?)` and `fromFile(path, format?)` accept `hocon` (default), `json`, `toml`, or `yaml`. HOCON file includes resolve relative to the file. Errors throw JavaScript exceptions.

Call `selector()` to create an independent selector; `set(key, value)` replaces a selection and `getConfig()` returns a snapshot. Unset or unknown values match as unset; unknown dimension names are ignored. Rank and equal-rank behavior follow the Rust core. Getters `getString`, `getI64`, `getF64`, and `getBool` use dot-separated paths and core coercion rules. `getI64` returns a JavaScript BigInt. `toObject()` recursively converts the selected tree into JavaScript objects and arrays; numbers become JavaScript Numbers and integers outside the safe integer range throw rather than silently lose precision. Objects are snapshots, not live views.
