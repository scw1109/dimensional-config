# Q3 load/strip compatibility notes

`tests/load.rs` exercises the Java simple and no-dimension fixtures and the
nested servant fixture, as well as quoted keys containing dots. The simple
fixture checks per-leaf duplication and sorted rank. The servant fixture also
loads its relative includes. These are fixture comparisons against the Java
behavior described in SPEC, not a runtime differential against Java.

The parser's public tree representation preserves literal quoted path segments,
so a quoted parent or leaf containing a dot is not split during stripping.
The loader stores these segments rather than reconstructing a dotted path.
However, Java searches rendered flattened paths for the first `dimension:`
anywhere, including accidental occurrences, and uses the next rendered quote.
This implementation searches actual key segments and parses the first such
segment without Java's rendered-path escaping. Keys with embedded quotes,
backslashes, or an incidental prefix, as well as nested dimension blocks, may
therefore behave differently; parity for those cases is not established.
Empty objects have no leaves and are deliberately not discovered, as in SPEC.
The parser's quoted lookup is used to copy top-level keys; unusual control
characters in top-level keys have not been verified.

The parser does not expose stable mutation of an unresolved config while
preserving its internal substitution and prior-value information. String and
file loads therefore resolve first, like the Java test suite's ConfigFactory
loads, and reject unresolved dimensional inputs supplied through `from_config`
rather than silently losing those internals. An unresolved no-dimension
`from_config` is returned unchanged. This is a known limitation for Q4:
selected/base substitution resolution after stripping requires a parser API
extension or another representation; it is not implemented here. Classpath
fallbacks and Java's loader environment are also not provided. Rank ties are
not guaranteed to follow Java's unspecified entry-set order.
