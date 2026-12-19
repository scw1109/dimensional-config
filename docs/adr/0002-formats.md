# ADR 0002: Initial format set

**Status:** Direction accepted; Q8–Q9 implementation pending.

HOCON remains the compatibility format, including its existing includes and
substitution expectations. Add TOML, YAML and JSON because they are widely
used configuration syntaxes and can express the common value tree. Q9 uses
HOCON by default and opt-in features for the others, documents dimension-key
quoting, format limitations and source-position errors, and compares shared
fixtures across all four. Semantic intersection is not full feature parity.

Defer XML (a different element/attribute model), INI/properties (limited nested
types and inconsistent dialects) and JSON5 (overlap with JSON/HOCON and another
syntax to maintain). This is a scope decision, not a permanent prohibition;
future proposals need demand, mapping rules, licenses and conformance tests.
