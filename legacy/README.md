# Deprecated Java implementation

This directory preserves the original Java/Typesafe Config implementation,
its original Maven project and tests. It is deprecated in favor of the Rust
core and the [JNI adapter](../java/README.md). It is retained for migration;
its eventual removal is an owner decision. It is not part of the root Maven
project or required by the Rust core. To run its historical tests separately,
use `mvn -f legacy/pom.xml test`.
