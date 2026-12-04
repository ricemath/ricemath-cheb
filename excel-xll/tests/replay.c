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
typedef XLOPER12 *(WINAPI *T_points)(double);
typedef Unary T_unary;
typedef Unary T_work;
typedef Unary T_eigen;
typedef Binary T_binary;
typedef XLOPER12 *(WINAPI *T_eval)(XLOPER12 *, double);
typedef XLOPER12 *(WINAPI *T_calculus)(double, double, XLOPER12 *, double);
typedef T_calculus T_on;
typedef T_calculus T_root;
typedef XLOPER12 *(WINAPI *T_total)(double, double, XLOPER12 *);
typedef XLOPER12 *(WINAPI *T_nth)(double, double, XLOPER12 *, double, double);
typedef T_nth T_between;
#define INV_points fn(v[0])
#define INV_unary fn(&a, (double)na + (strcmp(name, "series_multiply_x") == 0 ? 1 : 0))
#define INV_work fn(&a, (double)na)
#define INV_eigen fn(&a, v[0])
#define INV_binary fn(&a, &b, strcmp(name, "series_add") == 0 ? (double)(na > nb ? na : nb) : v[0])
#define INV_eval fn(&a, v[0])
#define INV_calculus fn(v[0], v[1], &a, (double)na + (strcmp(name, "integral") == 0 ? 1 : 0))
#define INV_total fn(v[0], v[1], &a)
#define INV_on fn(v[0], v[1], &a, v[2])
#define INV_root fn(v[0], v[1], &a, 256)
#define INV_nth fn(v[0], v[1], &a, v[2], (double)na)
#define INV_between fn(v[0], v[1], &a, v[2], v[3])
static XLOPER12 *invoke(HMODULE module, const char *name, double *v, SIZE_T n)
{
    SIZE_T start = 0, na = n, nb = 0;
    if (strcmp(name, "series_add") == 0 || strcmp(name, "series_multiply") == 0) {
        start = strcmp(name, "series_add") == 0 ? 1U : 2U;
        if (n < start || !(v[start - 1] >= 0 && v[start - 1] <= (double)(n - start))) { return NULL; }
        na = (SIZE_T)v[start - 1]; nb = n - start - na;
    } else {
        if (strcmp(name, "eval_series_on") == 0 || strcmp(name, "derivative_at") == 0 || strcmp(name, "derivative_n") == 0) { start = 3; }
        else if (strcmp(name, "integral_between") == 0) { start = 4; }
        else if (strcmp(name, "derivative") == 0 || strcmp(name, "integral") == 0 || strcmp(name, "definite_integral") == 0 || strcmp(name, "roots") == 0) { start = 2; }
        else if (strcmp(name, "eval_series") == 0 || strncmp(name, "barycentric_eval", 16) == 0 || strcmp(name, "hessenberg_eigenvalues") == 0) { start = 1; }
        if (n < start) { return NULL; } na = n - start;
    }
    static XLOPER12 storage[65536], other[4097];
    XLOPER12 a = array(v + start, na, storage), b = array(v + start + na, nb, other);
#define UDF(routine, id, shape, help) if (strcmp(name, #routine) == 0) { LOAD(T_##shape, fn, "xll_" #routine); return fn == NULL ? NULL : INV_##shape; }
#include "udf_list.h"
#undef UDF
    return NULL;
}
static int same(const XLOPER12 *actual, const double *expected, SIZE_T n, int32_t status)
{
    if (actual == NULL) { return 0; }
    if (status != 0) { int kind = status & 255; return actual->xltype == xltypeErr && actual->val.err == (kind >= 1 && kind <= 6 ? xlerrNum : xlerrValue); }
    const XLOPER12 *items = actual;
    if (actual->xltype == xltypeMulti) {
        if (actual->val.array.rows != 1 || actual->val.array.columns != (int32_t)n) { return 0; }
        items = actual->val.array.lparray;
    } else if (n != 1 || actual->xltype != xltypeNum) { return 0; }
    for (SIZE_T i = 0; i < n; ++i) {
        uint64_t a = 0, b = 0; memcpy(&a, &items[i].val.num, sizeof a); memcpy(&b, &expected[i], sizeof b);
        if (items[i].xltype != xltypeNum || a != b) { return 0; }
    }
    return 1;
}
static int replay_line(HMODULE module, char **fields, SIZE_T *skipped)
{
    int registered = 0;
    for (SIZE_T i = 0; i < sizeof procedures / sizeof procedures[0]; ++i) { if (strcmp(fields[2], procedures[i]) == 0) { registered = 1; } }
    if (!registered) { ++*skipped; return 0; }
    static double input[65536], expected[65536];
    SIZE_T n = decode(fields[5], input), out = decode(fields[7], expected);
    if (n > 65536 || out > 65536) { return 1; }
    return !same(invoke(module, fields[2], input, n), expected, out, (int32_t)strtol(fields[6], NULL, 10));
}
static int replay(HMODULE module, const char *path)
{
    FILE *file = fopen(path, "r"); if (file == NULL) { fprintf(stderr, "missing results file: %s\n", path); return 1; }
    static char line[1200000]; SIZE_T total = 0, checked = 0, skipped = 0, differences = 0; int ended = 0;
    while (fgets(line, sizeof line, file) != NULL) {
        if (strncmp(line, "END ", 4) == 0) { ended = !ended && strtoull(line + 4, NULL, 10) == total; break; }
        char *fields[9]; fields[0] = line; SIZE_T count = 1;
        for (char *c = line; *c != '\0'; ++c) { if (*c == '\t' && count < 9) { *c = '\0'; fields[count++] = c + 1; } }
        if (count != 9 || strcmp(fields[0], "R") != 0) { ++differences; continue; }
        ++total; if (strcmp(fields[1], "f64") != 0) { continue; }
        SIZE_T before = skipped; int bad = replay_line(module, fields, &skipped); if (before == skipped) { ++checked; }
        if (bad && differences++ < 10) { fprintf(stderr, "replay difference: %s %s\n", fields[2], fields[3]); }
    }
    int invalid = !ended || fgetc(file) != EOF || ferror(file); (void)fclose(file);
    printf("XLL replay: %llu checked f64 lines, %llu unregistered, %llu total, %llu differences\n", (unsigned long long)checked, (unsigned long long)skipped, (unsigned long long)total, (unsigned long long)differences);
    return invalid || checked == 0 || differences != 0;
}
