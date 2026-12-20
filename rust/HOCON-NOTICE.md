# HOCON parser attribution

`src/hocon` and the `tests/parser_*` tests include material derived from
`hocon-parser` 1.14.4, <https://github.com/o3co/rs.hocon>, copyright 2026
1o1 Co. Ltd., distributed under Apache-2.0. The upstream license is included
in `HOCON-LICENSE`. The parser was previously maintained here as a modified
fork; it is now integrated as `dimensional_config::hocon`.

Changes include repository-specific deferred-tree snapshots, placeholder
construction/access, literal-path removal and copying while preserving
unresolved history, and exposing the properties parser to the owned include
builder. During absorption module paths, documentation and selected upstream
tests were adapted to the enclosing crate; the implementation otherwise
retains the fork behavior.
