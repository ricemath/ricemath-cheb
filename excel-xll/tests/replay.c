/* Copyright (c) 2026 Kevin J. Rice. Included by the harness. */
#include <stdlib.h>
#include <inttypes.h>
static const char *const procedures[] = {
#define UDF(name, id, shape, help) #name,
#include "udf_list.h"
#undef UDF
};
static int coverage(HMODULE module)
{
    FILE *file = fopen("capi/include/ricemath_cheb.h", "r");
    if (file == NULL) { return 1; }
    char line[1024], name[128]; int missing = 0;
    while (fgets(line, sizeof line, file) != NULL) {
        if (sscanf(line, "int32_t rm_cheb_%127[^ (](", name) != 1 || strstr(name, "_f32") != NULL) { continue; }
        if (strncmp(name, "from_fn", 7) == 0 || strncmp(name, "error_", 6) == 0 ||
            strncmp(name, "barycentric_derivative", 22) == 0 || strcmp(name, "series_extrema") == 0 ||
            strcmp(name, "series_quotient") == 0 || strcmp(name, "series_compose") == 0) { continue; }
        int found = 0;
        for (SIZE_T i = 0; i < sizeof procedures / sizeof procedures[0]; ++i) {
            if (strcmp(name, procedures[i]) == 0) { char symbol[160]; (void)snprintf(symbol, sizeof symbol, "xll_%s", name); found = GetProcAddress(module, symbol) != NULL; }
        }
        if (!found) { fprintf(stderr, "missing UDF row: rm_cheb_%s\n", name); ++missing; }
    }
    (void)fclose(file); return missing;
}
static SIZE_T decode(char *field, double *out)
{
    if (*field == '\0' || strcmp(field, "-") == 0) { return 0; }
    SIZE_T n = 0; char *next = field;
    while (next != NULL && n < 65536) {
        char *end = NULL; uint64_t bits = strtoull(next, &end, 16);
        if (end == next || (SIZE_T)(end - next) != 16 || (*end != ',' && *end != '\0')) { return 65537; }
        memcpy(&out[n++], &bits, sizeof bits); next = *end == ',' ? end + 1 : NULL;
    }
    return next == NULL ? n : 65537;
}
static XLOPER12 array(double *data, SIZE_T len, XLOPER12 *storage)
{
    for (SIZE_T i = 0; i < len; ++i) { storage[i] = (XLOPER12){.val.num = data[i], .xltype = xltypeNum}; }
    return (XLOPER12){.val.array = {storage, 1, (int32_t)len}, .xltype = xltypeMulti};
}
/* Given fixture calls, when invoked through the DLL, then bits and errors match. */
static int replay(HMODULE module, const char *path);
