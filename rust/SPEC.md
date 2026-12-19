# Dimensional Config: Java reference and Rust direction

This is a description of the existing Java behavior, including quirks, not a
new validation policy. Paths below are relative to the repository root; method
names identify the relevant code. Legacy Java uses Typesafe Config 1.3.1 (`legacy/pom.xml`).
Only four test suites are on `master`. The fifth, `ParameterResolveDimensionalConfigTest`
and its two resources, are on `origin/ff/issue-9-parameter-resolve-tests`;
references to it below are explicitly marked **unmerged**, not master behavior.

## Definition and discovery

* At the root, `dimensions` is a config object mapped via `ConfigBeanFactory`
  to `DefinedDimensions`: `dimension-keys` is an ordered list of strings and
  `available-dimensions` is a map from key to a list of allowed strings.
  The setter retains only list-valued map entries; it does not independently
  validate agreement with `dimension-keys`. Defaults are empty collections.
  [Source: `DimensionalConfig` constructor, `DefinedDimensions` fields and
  setters; fixture: `legacy/src/test/resources/simple-dimensional-config.conf`.]
* If `hasPath("dimensions")` is false, selection returns the original `Config`
  unchanged, including its resolution state; `set` has no effect. A null path
  is not considered present by Typesafe Config. [Source: `DimensionalConfig`
  constructor; `DimensionalConfigSelector.getConfig`; test and fixture:
  `legacy/src/test/java/com/github/scw1109/config/NoDimensionConfigTest.java`,
  `legacy/src/test/resources/no-dimension-config.conf`.]
* Otherwise, scan `originalConfig.entrySet()` (flattened non-object leaves)
  for path strings **containing** `dimension:`; distinct full leaf paths are
  parsed, sorted, and later removed from base through the closing quote after
  the prefix. This is not a strict root-only block discovery: blocks can be
  nested, as in `servant`. Empty objects have no leaf to discover. Prefix
  occurrences outside the intended quoted segment and nested dimension blocks
  are not validated and may behave unexpectedly. [Source: `DimensionalConfig`
  constructor, `collectDimensionItems`, `buildConfigWithoutDimension`;
  `legacy/src/test/resources/servant/application.conf`.]
* Intended path segment syntax is quoted `"dimension:key=value;key2=value2"`,
  with literal semicolons and equals signs and no trimming or escaping by the
  dimension parser. It takes text between the first `dimension:` and next
  double quote, splits on `;`, then each pair on `=` and uses only elements
  0 and 1; duplicate keys overwrite earlier pairs. Order of pairs does not
  matter to index calculation but the original text is retained as the pattern.
  [Source: `DimensionalConfig.parseDimension`; fixture:
  `legacy/src/test/resources/simple-dimensional-config.conf`.]

## Index, matching, and precedence

* For each declared key in order, `buildIndex` uses the index of its value in
  the corresponding available list, or `-1` when absent or not found.
  Unrecognized dimension names in patterns or selector calls are ignored.
  Consequently an unknown *pattern value* becomes a wildcard, not an error;
  an unknown *selected value* behaves like unset, so it cannot match a
  recognized constrained value. `set` simply puts/replaces a string in the
  selector map. [Source: `DimensionalConfig.buildIndex`,
  `DimensionalConfigSelector.set`.]
* A pattern matches when every non-`-1` pattern index equals the selected
  index; `-1` matches anything. A fresh selector starts empty; omission does
  not match a concrete pattern. [Source: `DimensionItem.match`,
  `DimensionalConfigSelector` constructor; test:
  `SimpleDimensionalConfigTest.testConfig_default` and
  `testConfig_production_west` in `legacy/src/test/java/com/github/scw1109/config/`.]
* For `n` declared keys, constrained position `i` (zero-based) contributes
  `(n-i)*n+(i+1)` to rank. Sort ascending; later applied entries win. For three
  keys weights are 10, 8, 6: earlier keys win among single dimensions, but
  this is a sum, **not** an unconditional count-first specificity ordering
  (two later keys may outrank an earlier one). Equal ranks retain stream sort
  order, but the upstream `entrySet` order is not a documented tie-break;
  do not promise deterministic tie precedence. Different leaf paths of one
  pattern produce duplicate items because distinct happens before parsing.
  [Source: `DimensionItem` constructor; `DimensionalConfig.collectDimensionItems`;
  `SimpleDimensionalConfigTest.testConfig_production_west`,
  `testConfig_stage_east_internal`.]

## Selection, fallback, resolution and includes

* Base is original config without `dimensions` and each discovered dimension
  path segment subtree. For each matching pattern in rank order, scan the
  original leaf entries containing the exact quoted `"dimension:<pattern>"`,
  remove that segment from the path, collapse `..` and a leading dot, then
  apply the leaf with `withValue`. Thus a nested block overlays its enclosing
  path; later leaves overwrite earlier identical paths, while distinct object
  leaves survive. `mergedConfig.withFallback(base).resolve()` fills missing
  base leaves and resolves the result. Values/lists are replaced as values,
  not appended. [Source: `DimensionalConfig.buildConfigWithoutDimension`,
  `DimensionalConfigSelector.getConfig`; tests:
  `SimpleDimensionalConfigTest.testConfig_stage_east_internal`,
  `RealCaseDimensionalConfigTest`; fixtures: simple and servant resources.]
* Resolution timing depends on the supplied `Config`. `ConfigFactory.load`
  in the four master suites already resolves as part of loading; selection
  cannot retroactively change such a resolved substitution. Given unresolved
  input, Java attempts selection then `.resolve()`, but `entrySet()` and
  `getValue()` may themselves fail for unresolved values before that point.
  The **unmerged** parameter suite explicitly expects unresolved base
  references to resolve and missing references to fail at `getConfig`;
  these are desired regression cases, not evidence that master passes them.
  It also has a reference in a dimension block, but does not test selecting
  that block. [Source: selector `getConfig`; unmerged
  `ParameterResolveDimensionalConfigTest` and
  `parameter-resolve{,-missing}.conf`; `legacy/pom.xml` Typesafe version.]
* Includes are processed by the caller's Typesafe Config loader, not by this
  library. The tests use `ConfigFactory.load` classpath resources:
  `project1/project1.conf` includes dimensions, app1 and app2; app1 includes
  debug.conf *inside* the internal network block. Repeated production blocks
  from files combine. `servant/application.conf` includes connector and client
  blocks inside `servant`, with optional environment substitutions including
  `${?PORT}` overriding a previous port only when present. Classpath loading,
  reference/application/system fallbacks, missing/required includes and other
  HOCON behavior belong to Typesafe, not custom Java include code. [Tests:
  `FileIncludeDimensionalConfigTest`, `RealCaseDimensionalConfigTest`;
  all `legacy/src/test/resources/project1/*.conf` and `servant/*.conf`.]

## Error and edge behavior

* Wrong `dimensions` type, invalid bean field types, malformed HOCON,
  invalid paths, unresolved substitutions and wrong typed getters propagate
  Typesafe Config exceptions; this code does not wrap them. An absent or
  non-list available entry for a declared key can lead to a Java
  `NullPointerException` when that key is supplied. Missing `=` (or an empty
  trailing value discarded by Java `split`) can cause
  `ArrayIndexOutOfBoundsException`; no closing quote can cause
  `StringIndexOutOfBoundsException`. There is no dimension validation error
  for an unknown key/value. [Source: `DefinedDimensions.setAvailableDimensions`,
  `DimensionalConfig` constructor, `parseDimension`, `buildIndex`, selector
  `getConfig`; **unmerged** `ParameterResolveDimensionalConfigTest.testMissingReferenceFailsAtGetConfig`.]
* These exceptions are observable reference behavior, not a requirement to
  panic in Rust. Future API design must explicitly account for invalid input,
  absent dimensions, unknown values, equal rank and unresolved nodes; tests
  should distinguish intended compatibility from existing Java defects.

## HOCON evaluation and decision

**Provisional choice: `hocon-parser` 1.14.4**, not yet a crate dependency.
It is a better starting point than implementing a HOCON parser, conditional
on proving unresolved subtree extraction and path rewriting in Q3/Q4. Evidence
below is inspection of the published crates, not a claim of verified parity.

| Requirement | `hocon-parser` 1.14.4 evidence | `hocon` 0.9.0 evidence |
| --- | --- | --- |
| Quoted `dimension:` path keys | README advertises HOCON syntax and paths; quoted segment access and flattened leaf traversal still need a targeted test. | README claims HOCON paths/JSON; quoted segment behavior still needs a targeted test. |
| Substitution and timing | README documents deferred `parse_string_with_options(...resolve_substitutions(false))`, `with_fallback`, then `resolve`; optional/env supported. `src/lib.rs` builds an unresolved tree. | README claims substitutions; `src/lib.rs` `HoconLoader::hocon` calls internal merge then finalize, and `resolve` calls `hocon` first. No public Java-like unresolved edit/resolve workflow established. |
| Includes | README documents relative file includes, including nested content; no URL or JVM classpath support. Must verify both project1 and servant fixtures and classpath-equivalent loading. | README documents local and optional URL includes; need to verify nested relative fixture behavior. |
| Merge/fallback | README documents receiver-wins deep `with_fallback`; `src/config.rs` implements it and `resolve`. It exposes `keys`/`get_config`, but no public `with_value`, `without_path` or flattened `entry_set` was found in that file. Unresolved mutation/extraction is a critical gap, not proven solved. | README documents successive loads and duplicate object merging, but no documented public post-parse fallback preserving unresolved references was found. |
| Errors | README documents parse, resolve, type and missing errors. Compatibility with Java failure stages needs tests. | README says permissive `BadValue` by default, `strict` returns first error; strict mode would be necessary. |

Sources: [hocon-parser 1.14.4 README](https://docs.rs/crate/hocon-parser/1.14.4/source/README.md),
[config.rs](https://docs.rs/crate/hocon-parser/1.14.4/source/src/config.rs),
[lib.rs](https://docs.rs/crate/hocon-parser/1.14.4/source/src/lib.rs);
[hocon 0.9.0 README](https://docs.rs/crate/hocon/0.9.0/source/README.md),
[lib.rs](https://docs.rs/crate/hocon/0.9.0/source/src/lib.rs).
`cargo info` downloaded these exact versions for inspection. The candidate's
README claims 92.9% total spec coverage and 5/5 Lightbend equivalence suites;
these are upstream claims, not independent verification. It requires Rust 1.82.

Reject `hocon` for now because its public finalize-first lifecycle is a poor
fit for selection before resolution; reject a homegrown subset for now because
includes, concatenation, optional substitutions and fallback would be easy to
get wrong. Neither crate has been shown to implement Java's complete loader,
system property and classpath semantics. Before committing to the candidate,
run differential tests against Java for quoted nested keys, same-key include
merging, unresolved leaf traversal/removal and relocation, selected/base
references, optional environment overrides, missing required references,
fallback and rank ties. If public APIs cannot preserve unresolved nodes, assess
an upstream extension or a small adapter without relying on unstable resolver
internals; reconsider the parser choice before implementing a partial parser.
