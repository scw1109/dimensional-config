#!/bin/sh
set -eu
cd "$(dirname "$0")"
cargo build
cc -std=c11 -Wall -Wextra -Werror -Iinclude tests/smoke.c -Ltarget/debug -ldimensional_config_ffi -Wl,-rpath,"$PWD/target/debug" -o target/debug/ffi-smoke
target/debug/ffi-smoke
nm -D --defined-only target/debug/libdimensional_config_ffi.so | awk '{print $3}' | grep '^dc_' | sort > target/debug/exports.txt
grep -oE 'dc_[a-z0-9_]+\(' include/dimensional_config.h | tr -d '(' | sort > target/debug/header-symbols.txt
diff -u target/debug/header-symbols.txt target/debug/exports.txt
echo "Header/export parity passed"
