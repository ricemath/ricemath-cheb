/* Copyright (c) 2026 Kevin J. Rice. Included by the harness. */
#include <stdlib.h>
#include <inttypes.h>
static const char *const procedures[] = {
#define UDF(name, id, shape, help) #name,
#include "udf_list.h"
#undef UDF
};
#include "number_forms.h"
static int coverage(HMODULE module)
{
    FILE *file = fopen("capi/include/ricemath_cheb.h", "r");
    if (file == NULL) { return 1; }
    char line[1024]; char name[128]; int missing = 0;
    while (fgets(line, sizeof line, file) != NULL) {
        if (sscanf(line, "int32_t rm_cheb_%127[^ (](", name) != 1 || strstr(name, "_f32") != NULL || deferred_number_form(name)) { continue; }
        if (strncmp(name, "from_fn", 7) == 0 || strncmp(name, "minimax", 7) == 0 || strncmp(name, "error_", 6) == 0 ||
            strncmp(name, "barycentric_derivative", 22) == 0) { continue; }
        /* The other languages get the batch calls with a later task. */
        if (strcmp(name, "eval_series_batch") == 0 || strcmp(name, "eval_series_on_batch") == 0) { continue; }
        int found = 0;
        for (SIZE_T i = 0; i < sizeof procedures / sizeof procedures[0]; ++i) {
            if (strcmp(name, procedures[i]) == 0) { char symbol[160]; (void)snprintf(symbol, sizeof symbol, "xll_%s", name); found = GetProcAddress(module, symbol) != NULL; }
        }
        if (!found) { fprintf(stderr, "missing UDF row: rm_cheb_%s\n", name); ++missing; }
    }
    (void)fclose(file); return missing;
}
static SIZE_T decode(const char *field, double *out)
{
    if (*field == '\0' || strcmp(field, "-") == 0) { return 0; }
    SIZE_T n = 0; const char *next = field;
    while (next != NULL && n < 65536) {
        char *end = NULL; uint64_t bits = strtoull(next, &end, 16);
        if (end == next || (SIZE_T)(end - next) != 16 || (*end != ',' && *end != '\0')) { return 65537; }
        memcpy(&out[n++], &bits, sizeof bits); next = *end == ',' ? end + 1 : NULL;
    }
    return next == NULL ? n : 65537;
}
static XLOPER12 array(const double *data, SIZE_T len, XLOPER12 *storage)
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
#define UDF(routine, id, shape, help) static XLOPER12 *invoke_##routine(HMODULE module, const double *v, XLOPER12 *left, XLOPER12 *right, SIZE_T na, SIZE_T nb) { (void)v; (void)na; (void)nb; (void)left; (void)right; const char *name = #routine; (void)name; LOAD(T_##shape, fn, "xll_" #routine); return fn == NULL ? NULL : INV_##shape; }
#define a (*left)
#define b (*right)
#include "udf_list.h"
#undef a
#undef b
#undef UDF
static SIZE_T input_start(const char *name)
{
    if (strcmp(name, "eval_series_on") == 0 || strcmp(name, "derivative_at") == 0 || strcmp(name, "derivative_n") == 0) { return 3; }
    if (strcmp(name, "integral_between") == 0) { return 4; }
    if (strcmp(name, "derivative") == 0 || strcmp(name, "integral") == 0 || strcmp(name, "definite_integral") == 0 || strcmp(name, "roots") == 0) { return 2; }
    return strcmp(name, "eval_series") == 0 || strncmp(name, "barycentric_eval", 16) == 0 || strcmp(name, "hessenberg_eigenvalues") == 0 ? 1U : 0U;
}
static XLOPER12 *invoke(HMODULE module, const char *name, const double *v, SIZE_T n)
{
    SIZE_T start = input_start(name); SIZE_T na; SIZE_T nb = 0;
    if (strcmp(name, "series_add") == 0 || strcmp(name, "series_multiply") == 0) {
        start = strcmp(name, "series_add") == 0 ? 1U : 2U;
        if (n < start || !(v[start - 1] >= 0 && v[start - 1] <= (double)(n - start))) { return NULL; }
        na = (SIZE_T)v[start - 1]; nb = n - start - na;
    } else { if (n < start) { return NULL; } na = n - start; }
    if (nb > 4097) { return NULL; }
    static XLOPER12 storage[65536]; static XLOPER12 other[4097];
    XLOPER12 a = array(v + start, na, storage); XLOPER12 b = array(v + start + na, nb, other);
    typedef XLOPER12 *(*Invoker)(HMODULE, const double *, XLOPER12 *, XLOPER12 *, SIZE_T, SIZE_T);
    static const Invoker calls[] = {
#define UDF(routine, id, shape, help) invoke_##routine,
#include "udf_list.h"
#undef UDF
    };
    for (SIZE_T i = 0; i < sizeof procedures / sizeof procedures[0]; ++i) { if (strcmp(name, procedures[i]) == 0) { return calls[i](module, v, &a, &b, na, nb); } }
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
        uint64_t a = 0; uint64_t b = 0; memcpy(&a, &items[i].val.num, sizeof a); memcpy(&b, &expected[i], sizeof b);
        if (items[i].xltype != xltypeNum || a != b) { return 0; }
    }
    return 1;
}
static int replay_line(HMODULE module, char **fields, SIZE_T *skipped)
{
    int registered = 0;
    for (SIZE_T i = 0; i < sizeof procedures / sizeof procedures[0]; ++i) { if (strcmp(fields[2], procedures[i]) == 0) { registered = 1; } }
    if (!registered) { ++*skipped; return 0; }
    static double input[65536]; static double expected[65536];
    SIZE_T n = decode(fields[5], input); SIZE_T out = decode(fields[7], expected);
    if (n > 65536 || out > 65536) { return 1; }
    return !same(invoke(module, fields[2], input, n), expected, out, (int32_t)strtol(fields[6], NULL, 10));
}
static int fields_of(char *line, char **fields)
{
    fields[0] = line; SIZE_T count = 1;
    for (char *c = line; *c != '\0'; ++c) { if (*c == '\t' && count < 9) { *c = '\0'; fields[count++] = c + 1; } }
    return count == 9 && strcmp(fields[0], "R") == 0;
}
static int replay(HMODULE module, const char *path)
{
    FILE *file = fopen(path, "r"); if (file == NULL) { fprintf(stderr, "missing results file: %s\n", path); return 1; }
    static char line[1200000]; SIZE_T total = 0; SIZE_T checked = 0; SIZE_T skipped = 0; SIZE_T differences = 0; int ended = 0;
    while (fgets(line, sizeof line, file) != NULL) {
        if (strncmp(line, "END ", 4) == 0) { ended = !ended && strtoull(line + 4, NULL, 10) == total; break; }
        char *fields[9];
        if (!fields_of(line, fields)) { ++differences; continue; }
        ++total; if (strcmp(fields[1], "f64") != 0) { continue; }
        SIZE_T before = skipped; int bad = replay_line(module, fields, &skipped); if (before == skipped) { ++checked; }
        if (bad && differences++ < 10) { fprintf(stderr, "replay difference: %s %s\n", fields[2], fields[3]); }
    }
    int invalid = !ended || fgetc(file) != EOF || ferror(file); (void)fclose(file);
    printf("XLL replay: %llu checked f64 lines, %llu unregistered, %llu total, %llu differences\n", (unsigned long long)checked, (unsigned long long)skipped, (unsigned long long)total, (unsigned long long)differences);
    return invalid || checked == 0 || differences != 0;
}
