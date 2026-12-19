#ifndef DIMENSIONAL_CONFIG_H
#define DIMENSIONAL_CONFIG_H

#include <stdarg.h>
#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>

enum DcStatus
#if defined(__cplusplus) || __STDC_VERSION__ >= 202311L
  : int32_t
#endif // defined(__cplusplus) || __STDC_VERSION__ >= 202311L
 {
  DcStatus_Ok = 0,
  DcStatus_InvalidArgument = 1,
  DcStatus_LoadError = 2,
  DcStatus_AccessError = 3,
  DcStatus_Panic = 4,
};
#ifndef __cplusplus
#if __STDC_VERSION__ >= 202311L
typedef enum DcStatus DcStatus;
#else
typedef int32_t DcStatus;
#endif // __STDC_VERSION__ >= 202311L
#endif // __cplusplus

enum DcFormat
#if defined(__cplusplus) || __STDC_VERSION__ >= 202311L
  : int32_t
#endif // defined(__cplusplus) || __STDC_VERSION__ >= 202311L
 {
  DcFormat_Hocon = 0,
  DcFormat_Json = 1,
  DcFormat_Toml = 2,
  DcFormat_Yaml = 3,
};
#ifndef __cplusplus
#if __STDC_VERSION__ >= 202311L
typedef enum DcFormat DcFormat;
#else
typedef int32_t DcFormat;
#endif // __STDC_VERSION__ >= 202311L
#endif // __cplusplus

typedef struct DcHandle DcHandle;

#ifdef __cplusplus
extern "C" {
#endif // __cplusplus

DcStatus dc_load_string(const char *input, int32_t format, struct DcHandle **out);

DcStatus dc_load_file(const char *path, int32_t format, struct DcHandle **out);

DcStatus dc_selector_set(struct DcHandle *handle, const char *key, const char *value);

DcStatus dc_selector_new(struct DcHandle *handle, struct DcHandle **out);

DcStatus dc_get_json(struct DcHandle *handle, char **out);

DcStatus dc_get_i64(struct DcHandle *handle, const char *path, int64_t *out);

DcStatus dc_get_f64(struct DcHandle *handle, const char *path, double *out);

DcStatus dc_get_bool(struct DcHandle *handle, const char *path, bool *out);

DcStatus dc_get_string(struct DcHandle *handle, const char *path, char **out);

const char *dc_error_message(void);

void dc_handle_free(struct DcHandle *handle);

void dc_string_free(char *value);

#ifdef __cplusplus
}  // extern "C"
#endif  // __cplusplus

#endif  /* DIMENSIONAL_CONFIG_H */
