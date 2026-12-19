# Versioning policy

The project is pre-1.0 and unpublished. While versions are `0.y.z`, an
incompatible public API or behavior change increments `y`; compatible fixes
increment `z`. Once 1.0 is declared, incompatible public API or documented
behavior changes require a major version; backward-compatible additions use a
minor version, and backward-compatible fixes a patch version. Security fixes
that require breakage will be explicitly documented.

Each language package and the C ABI must state its own compatibility and
native distribution guarantees before a stable release. Internal modules,
vendored parser APIs, undocumented tie ordering and experimental APIs have no
stability promise. Document migrations and behavioral changes in the
[changelog](../CHANGELOG.md). Version policy is not authorization to publish.
