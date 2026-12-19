# C ABI

Build from the repository root with `cargo build --release -p dimensional-config-ffi`. This produces the platform's
shared and static libraries; link C clients against `dimensional_config_ffi`
and include `include/dimensional_config.h`. Regenerate the checked-in header
with `cbindgen --config cbindgen.toml --crate dimensional-config-ffi --output include/dimensional_config.h`.
Run `./smoke.sh` for the C integration test and export/header parity check.

All input strings, including file paths, must be valid UTF-8, NUL-terminated
and readable for the duration of the call. Paths in getters are dot-separated
literal segments; keys containing dots cannot be addressed with this API.
Formats are `DcFormat` constants passed as an integer; unsupported values are
rejected. HOCON substitutions are resolved while loading, before selection,
as in the core format adapter. HOCON files support relative includes.

Each successful load gives the caller one opaque handle, freed exactly once
with `dc_handle_free`. A handle contains its own mutable selector: set replaces
the value for a dimension, and selection follows the Rust core's semantics
(including silently ignoring unknown names/values). Getters apply the current
selector each time. For independent selections load independent handles.
Alternatively, `dc_selector_new` creates an independent selector from a handle,
with no selected values; it remains valid after the original handle is freed.
`dc_get_json` returns the entire selected object as JSON, preserving number text
when valid JSON; it fails for numbers JSON cannot represent. Its result follows
the same ownership rules as `dc_get_string`.
String results are newly allocated and must be freed exactly once with
`dc_string_free`, never `free`. Both free functions accept NULL. Do not use a
handle or string after freeing it, pass pointers from elsewhere to these free
functions, modify returned strings, or concurrently access a handle if any
thread may access it. The caller must ensure all non-NULL pointers are valid,
properly aligned and writable where required, and do not alias mutable inputs.
Invalid non-NULL pointers, double frees and data races are undefined behavior.

Status-returning functions return `DcStatus_Ok` on success. Errors return a
nonzero status and set a per-thread diagnostic available via
`dc_error_message()`. That borrowed pointer remains valid only until the next
status-returning call on the same thread or thread exit; copy it if needed.
Successful status calls clear it. Load and string output pointers are set to
NULL on failure when the output pointer is valid; scalar outputs are unchanged
on failure. Rust unwinding panics are caught at every ABI entry point; panic
status is reported for status-returning calls. Abort, allocation failure, UB
and foreign exceptions cannot be caught. Do not compile with panic=abort if
panic recovery is required.
