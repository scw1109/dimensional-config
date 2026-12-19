# ADR 0001: Pure Rust core

**Status:** Direction accepted for phase 2; implementation pending Q8.

## Context and decision

Mission #5 replaces the Java implementation with a Rust engine. The core owns
its value and error types and does not depend on a Java library or runtime.
Format parsers and language interfaces are adapters, not semantic authorities.
`rust/SPEC.md` and existing tests describe the compatibility baseline.

## Consequences and alternatives

This makes native and non-JVM consumers possible and avoids parser type leaks,
but requires a breaking API migration and explicit unresolved HOCON handling.
Keeping Java as the engine would require a JVM for all clients and contradict
the mission. Embedding a parser's public value types in the core is rejected:
it couples all consumers to that parser and obstructs multiple formats.
