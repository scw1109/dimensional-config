#include "dimensional_config.h"
#include <assert.h>
#include <math.h>
#include <stdio.h>
#include <string.h>

int main(void) {
    const char *json = "{\"dimensions\":{\"dimension-keys\":[\"env\"],"
        "\"available-dimensions\":{\"env\":[\"dev\",\"prod\"]}},"
        "\"name\":\"base\",\"count\":42,\"ratio\":1.5,\"enabled\":true,"
        "\"dimension:env=prod\":{\"name\":\"production\"}}";
    DcHandle *h = NULL;
    char *s = NULL;
    int64_t n = 0;
    double d = 0;
    bool b = false;
    assert(dc_load_string(json, DcFormat_Json, &h) == DcStatus_Ok && h);
    assert(dc_selector_set(h, "env", "prod") == DcStatus_Ok);
    assert(dc_get_string(h, "name", &s) == DcStatus_Ok);
    assert(strcmp(s, "production") == 0);
    dc_string_free(s);
    assert(dc_get_i64(h, "count", &n) == DcStatus_Ok && n == 42);
    assert(dc_get_f64(h, "ratio", &d) == DcStatus_Ok && fabs(d - 1.5) < 0.001);
    assert(dc_get_bool(h, "enabled", &b) == DcStatus_Ok && b);
    assert(dc_get_i64(h, "missing", &n) == DcStatus_AccessError);
    assert(strlen(dc_error_message()) > 0);
    dc_handle_free(h);
    h = NULL;
    assert(dc_load_file("../tests/fixtures/formats/conformance.json", DcFormat_Json, &h) == DcStatus_Ok);
    dc_handle_free(h);
    h = NULL;
    assert(dc_load_string("{", DcFormat_Json, &h) == DcStatus_LoadError && !h);
    assert(dc_load_string("{}", 12345, &h) == DcStatus_InvalidArgument && !h);
    assert(dc_load_string(NULL, DcFormat_Json, &h) == DcStatus_InvalidArgument);
    assert(dc_load_string("name = \"toml\"", DcFormat_Toml, &h) == DcStatus_Ok);
    dc_handle_free(h);
    assert(dc_load_string("name: yaml", DcFormat_Yaml, &h) == DcStatus_Ok);
    dc_handle_free(h);
    assert(dc_load_string("name = hocon", DcFormat_Hocon, &h) == DcStatus_Ok);
    dc_handle_free(h);
    h = NULL;
    assert(dc_load_file("does-not-exist", DcFormat_Hocon, &h) == DcStatus_LoadError && !h);
    dc_handle_free(NULL);
    dc_string_free(NULL);
    puts("C smoke test passed");
    return 0;
}
