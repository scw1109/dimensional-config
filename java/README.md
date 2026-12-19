# Java adapter and migration

The Java API calls a JNI shared library implemented in Rust. It has no runtime
dependency on Typesafe Config. It is not a drop-in binary replacement for the
old Java artifact: choose a distinct artifact name and migrate source code.
No artifacts are published by this project.

## Build and test

Prerequisites: JDK 8 or newer, Maven 3, and a Rust toolchain with cargo and
the platform's native linker. Build for the same OS and CPU architecture as the
JVM; cross-compilation also needs the target toolchain and linker.

From the repository root:

```sh
cargo build --manifest-path java/jni/Cargo.toml --locked
mvn test
```

Maven's test configuration adds `java/jni/target/debug` to the JVM library
path. `mvn package` creates a Java-only JAR; it does not bundle the native
library. For an optimized native library, use
`cargo build --release --manifest-path java/jni/Cargo.toml --locked`.

For applications, put the native library on `java.library.path` at JVM startup:

| OS | Library filename | Example JVM option |
| --- | --- | --- |
| Linux | `libdimensional_config_jni.so` | `-Djava.library.path=/absolute/path/to/native` |
| macOS | `libdimensional_config_jni.dylib` | `-Djava.library.path=/absolute/path/to/native` |
| Windows | `dimensional_config_jni.dll` | `-Djava.library.path=C:\absolute\path\to\native` |

Alternatively use `-Ddimensional.config.native=/absolute/path/to/the/library`
to load an exact file with `System.load`. Set the property before any adapter
class is initialized. An incompatible architecture, absent library or missing
OS runtime dependency raises `UnsatisfiedLinkError`. Linux, macOS and Windows
use the standard cargo linker for the chosen target; only Linux is currently
exercised in CI. Distribute the JAR and a matching native library together
using your own deployment mechanism.

## API and migration

Old code used `DimensionalConfig.buildFrom(ConfigFactory.parseFile(file))`,
then `selector().set(...).getConfig()` returned a Typesafe `Config`. Replace it
with:

```java
import com.github.scw1109.config.*;
import java.nio.file.Paths;

try (DimensionalConfig config = DimensionalConfig.fromFile(Paths.get("app.conf"));
     DimensionalConfigSelector selector = config.selector()) {
    selector.set("environment", "prod");
    try (SelectedConfig result = selector.getConfig()) {
        System.out.println(result.getString("app.name"));
        long port = result.getLong("app.port");
    }
}
```

`fromString` and `fromFile` default to HOCON; pass `Format.JSON`, `TOML`, or
`YAML` explicitly for other syntaxes. File-based HOCON supports relative
includes. HOCON is selected before substitutions are resolved; parse errors
are reported at load and resolution errors at `getConfig`. Other formats
use the core format adapters. A selector is independent of other selectors;
each `getConfig()` returns a resolved snapshot unaffected by later changes.
Unknown selector names and values follow the core behavior, acting as unset.
Repeated `set` replaces the previous value.

All three objects own native resources and implement `AutoCloseable`: close
them deterministically, preferably using try-with-resources. Closing a parent
does not invalidate a previously created selector or result. Close is
idempotent; use after close throws `IllegalStateException`. Concurrent calls
on one object are serialized. Parsing, resolution, missing paths and type
errors throw `ConfigException`.

The returned `SelectedConfig` exposes `getString`, `getLong`, `getDouble`, and
`getBoolean`; paths are dot-separated literal segments, so literal dots in
keys cannot be addressed. It does not expose Typesafe `Config` objects, lists,
arbitrary subtrees, `ConfigFactory` merging, bean mapping, or its full path
syntax. Move those operations into the application or retain the deprecated
implementation until the needed API is provided; do not cast the new result to
Typesafe `Config`. There is no `buildFrom(com.typesafe.config.Config)`:
pass source text or a file instead, preserving unresolved HOCON if selection
must affect substitutions. This adapter uses the core's deferred HOCON
pipeline; the core documents remaining parity limitations for that pipeline.

## Dependency boundary

The Rust core has no Java or JNI library dependency: inspect
`cargo tree --manifest-path rust/Cargo.toml --all-features`. The JNI crate
depends on the core and `jni`, not the reverse; inspect
`cargo tree --manifest-path java/jni/Cargo.toml`. The root Java project
depends only on JUnit for tests. The historical Typesafe dependency exists
only in `legacy/pom.xml`.
