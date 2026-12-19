#!/bin/sh
set -eu
cd "$(dirname "$0")"
cargo build -p dimensional-config-ffi
target="${CARGO_TARGET_DIR:-$PWD/../../target}/debug"
cc -std=c11 -Wall -Wextra -Werror -Iinclude tests/smoke.c -L"$target" -ldimensional_config_ffi -Wl,-rpath,"$target" -o "$target/ffi-smoke"
"$target/ffi-smoke"
nm -D --defined-only "$target/libdimensional_config_ffi.so" | awk '{print $3}' | grep '^dc_' | sort > "$target/exports.txt"
grep -oE 'dc_[a-z0-9_]+\(' include/dimensional_config.h | tr -d '(' | sort > "$target/header-symbols.txt"
diff -u "$target/header-symbols.txt" "$target/exports.txt"
echo "Header/export parity passed"
