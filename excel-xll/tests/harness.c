/* Copyright (c) 2026 Kevin J. Rice */
#include "xll_abi.h"
#include "ricemath_cheb.h"
#include <minwindef.h>
#include <libloaderapi.h>
#include <errhandlingapi.h>
#include <winnls.h>
#include <stringapiset.h>
#include <wchar.h>
#include <basetsd.h>
#include <stdint.h>
#include <stddef.h>
#include <stdio.h>
#include <string.h>
#include <stdlib.h>
#include <math.h>

static int failures, registrations[64], frees;
static int fail_register, fail_coerce;
static const char *const ids[] = {
#define UDF(name, id, shape, help) "CHEB." #id,
#include "udf_list.h"
#undef UDF
};
static const char *const types[] = {
#define TYPE_minimax_length "QB$"
#define TYPE_version "Q$"
#define TYPE_fast "QQB$"
#define TYPE_uncertain "QQQB$"
#define TYPE_ueval "QQQB$"
#define TYPE_amplitude "QBBBB$"
#define TYPE_length "QB$"
#define TYPE_binwork "QQQB$"
#define TYPE_extrema "QBBQ$"
#define TYPE_binary "QQQB$"
#define TYPE_unary "QQB$"
#define TYPE_work "QQB$"
#define TYPE_points "QB$"
#define TYPE_eval "QQB$"
#define TYPE_on "QBBQB$"
#define TYPE_calculus "QBBQB$"
#define TYPE_total "QBBQ$"
#define TYPE_nth "QBBQBB$"
#define TYPE_between "QBBQBB$"
#define TYPE_root "QBBQB$"
#define TYPE_eigen "QQB$"
#define UDF(name, id, shape, help) TYPE_##shape,
#include "udf_list.h"
#undef UDF
};
static void check(int ok) { if (!ok) { ++failures; } }
static int equals(const XLOPER12 *value, const char *text)
{
    SIZE_T len = strlen(text);
    if (value->xltype != xltypeStr || value->val.str == NULL || value->val.str[0] != len) { return 0; }
    for (SIZE_T i = 0; i < len; ++i) { if (value->val.str[i + 1] != (XCHAR)(unsigned char)text[i]) { return 0; } }
    return 1;
}
__declspec(dllexport) int WINAPI MdCallBack12(int fn, int count, XLOPER12 **args, XLOPER12 *result);
int WINAPI MdCallBack12(int fn, int count, XLOPER12 **args, XLOPER12 *result)
{
    static XCHAR module[] = {8, 't', 'e', 's', 't', '.', 'x', 'l', 'l'};
    if (fn == xlGetName) { result->xltype = xltypeStr; result->val.str = module; return xlretSuccess; }
    if (fn == xlFree) { ++frees; return xlretSuccess; }
    if (fn == xlCoerce && count == 2) {
        if (fail_coerce) { return 1; }
        check(args[1]->xltype == xltypeInt && args[1]->val.w == xltypeMulti);
        *result = *args[0]; return xlretSuccess;
    }
    if (fn == xlfRegister && count >= 10) {
        int found = 0;
        for (SIZE_T i = 0; i < sizeof ids / sizeof ids[0]; ++i) {
            if (equals(args[3], ids[i])) { ++registrations[i]; ++found; check(equals(args[2], types[i])); }
        }
        check(found == 1 && equals(args[6], "ricemath cheb"));
        result->xltype = fail_register ? xltypeErr : xltypeNum;
        return xlretSuccess;
    }
    ++failures; return 1;
}
#define LOAD(type, variable, symbol) type variable; do { FARPROC address = GetProcAddress(module, symbol); _Static_assert(sizeof(variable) == sizeof address, "function pointer size"); memcpy((void *)&(variable), (const void *)&address, sizeof(variable)); check((variable) != NULL); } while (0)
typedef int (WINAPI *Lifecycle)(void);
typedef XLOPER12 *(WINAPI *Binary)(XLOPER12 *, XLOPER12 *, double);
typedef XLOPER12 *(WINAPI *Unary)(XLOPER12 *, double);
typedef XLOPER12 *(WINAPI *Manager)(XLOPER12 *);
static void compare(const XLOPER12 *result, const double *expected, SIZE_T len)
{
    check(result != NULL);
    if (result == NULL) { return; }
    check(result->xltype == xltypeMulti);
    if (result->xltype != xltypeMulti) { return; }
    check(result->val.array.rows == 1 && result->val.array.columns == (int32_t)len);
    if (result->val.array.rows != 1 || result->val.array.columns != (int32_t)len) { return; }
    for (SIZE_T i = 0; i < len; ++i) {
        check(result->val.array.lparray[i].xltype == xltypeNum);
        uint64_t actual_bits = 0; uint64_t expected_bits = 0;
        memcpy(&actual_bits, &result->val.array.lparray[i].val.num, sizeof actual_bits);
        memcpy(&expected_bits, &expected[i], sizeof expected_bits); check(actual_bits == expected_bits);
    }
}
static void check_registration(void)
{
    for (SIZE_T i = 0; i < sizeof ids / sizeof ids[0]; ++i) { check(registrations[i] == 1); }
}
/* Copyright (c) 2026 Kevin J. Rice. Included by the harness. */
#include <stdlib.h>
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
        if (strncmp(name, "from_fn", 7) == 0 || (strcmp(name, "minimax") == 0 || strcmp(name, "minimax_weighted") == 0) || strncmp(name, "error_", 6) == 0 ||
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
typedef T_points T_minimax_length;
typedef XLOPER12 *(WINAPI *T_version)(void);
typedef Unary T_fast;
typedef Binary T_uncertain;
typedef Binary T_ueval;
typedef T_points T_length;
typedef XLOPER12 *(WINAPI *T_amplitude)(double, double, double, double);
typedef Unary T_eigen;
typedef Binary T_binary;
typedef Binary T_binwork;
typedef XLOPER12 *(WINAPI *T_eval)(XLOPER12 *, double);
typedef XLOPER12 *(WINAPI *T_calculus)(double, double, XLOPER12 *, double);
typedef T_calculus T_on;
typedef T_calculus T_root;
typedef XLOPER12 *(WINAPI *T_total)(double, double, XLOPER12 *);
typedef XLOPER12 *(WINAPI *T_nth)(double, double, XLOPER12 *, double, double);
typedef T_nth T_between;
typedef T_total T_extrema;
#define INV_minimax_length fn(v[0])
#define INV_version fn()
#define INV_extrema fn(v[0], v[1], &a)
#define INV_binwork fn(&a, &b, v[0])
#define INV_points fn(v[0])
#define INV_fast fn(&a, (double)na)
#define INV_uncertain fn(&a, &b, (double)na)
#define INV_ueval fn(&a, &b, v[0])
#define INV_amplitude fn(v[0], v[1], v[2], v[3])
#define INV_length fn(v[0])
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
    if (strcmp(name, "derivative") == 0 || strcmp(name, "integral") == 0 || strcmp(name, "definite_integral") == 0 || strcmp(name, "roots") == 0 || strcmp(name, "series_extrema") == 0) { return 2; }
    return strcmp(name, "eval_series") == 0 || strncmp(name, "barycentric_eval", 16) == 0 || strncmp(name, "barycentric_derivative", 22) == 0 || strcmp(name, "hessenberg_eigenvalues") == 0 ? 1U : 0U;
}
static XLOPER12 *invoke(HMODULE module, const char *name, const double *v, SIZE_T n)
{
    SIZE_T start = input_start(name); SIZE_T na; SIZE_T nb = 0;
    if (strcmp(name, "series_add") == 0 || strcmp(name, "series_multiply") == 0 || strcmp(name, "series_quotient") == 0 || strcmp(name, "series_compose") == 0 || strcmp(name, "values_to_coeffs_u") == 0 || strcmp(name, "coeffs_to_values_u") == 0 || strcmp(name, "eval_series_u") == 0) {
        start = strcmp(name, "series_add") == 0 || strcmp(name, "values_to_coeffs_u") == 0 || strcmp(name, "coeffs_to_values_u") == 0 ? 1U : 2U;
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
    static char line[1200000]; SIZE_T total = 0; SIZE_T checked = 0; SIZE_T skipped = 0; SIZE_T differences = 0; SIZE_T segment = 0; int ended = 0;
    while (fgets(line, sizeof line, file) != NULL) {
        if (strncmp(line, "END ", 4) == 0) { if (strtoull(line + 4, NULL, 10) != segment) { ++differences; } ended = 1; segment = 0; continue; }
        char *fields[9];
        if (!fields_of(line, fields)) { ++differences; continue; }
        ended = 0; ++segment; ++total; if (strcmp(fields[1], "f64") != 0) { continue; }
        SIZE_T before = skipped; int bad = replay_line(module, fields, &skipped); if (before == skipped) { ++checked; }
        if (bad && differences++ < 10) { fprintf(stderr, "replay difference: %s %s\n", fields[2], fields[3]); }
    }
    int invalid = !ended || ferror(file); (void)fclose(file);
    printf("XLL replay: %llu checked f64 lines, %llu unregistered, %llu total, %llu differences\n", (unsigned long long)checked, (unsigned long long)skipped, (unsigned long long)total, (unsigned long long)differences);
    return invalid || checked == 0 || differences != 0;
}

/* Given the guide, when the exported UDFs run, then its example and table match. */
static int docs_example_line(char *line, SIZE_T capacity, const char *label, const XLOPER12 *value)
{
    int used = snprintf(line, capacity, "%s =", label);
    if (used < 0 || (SIZE_T)used >= capacity || value == NULL) { return 1; }
    if (value->xltype == xltypeErr) {
        if (value->val.err != xlerrNum) { return 1; }
        int added = snprintf(line + used, capacity - (SIZE_T)used, " #NUM!");
        return added < 0 || (SIZE_T)added >= capacity - (SIZE_T)used;
    }
    const XLOPER12 *items = value;
    SIZE_T count = 1;
    if (value->xltype == xltypeMulti) {
        if (value->val.array.rows != 1 || value->val.array.columns <= 0 || value->val.array.lparray == NULL) { return 1; }
        count = (SIZE_T)value->val.array.columns; items = value->val.array.lparray;
    }
    for (SIZE_T i = 0; i < count; ++i) {
        if (items[i].xltype != xltypeNum) { return 1; }
        int added = snprintf(line + used, capacity - (SIZE_T)used, " %.12g", items[i].val.num);
        if (added < 0 || (SIZE_T)added >= capacity - (SIZE_T)used) { return 1; }
        used += added;
    }
    return 0;
}
static int docs_examples(HMODULE module, char lines[4][256])
{
    static const struct { const char *name, *label; double input[5]; SIZE_T count; } cases[] = {
        {"eval_series", "CHEB.EVAL_SERIES({1.5,2,0.5},0.5)", {0.5, 1.5, 2, 0.5}, 4},
        {"definite_integral", "CHEB.DEFINITE_INTEGRAL(0,2,{1.5,2,0.5})", {0, 2, 1.5, 2, 0.5}, 5},
        {"series_from_monomial", "CHEB.SERIES_FROM_MONOMIAL({1,2,3},3)", {1, 2, 3}, 3},
        {"chebyshev_points_first", "CHEB.CHEBYSHEV_POINTS_FIRST(0)", {0}, 1}
    };
    int bad = 0;
    for (SIZE_T i = 0; i < 4; ++i) {
        bad |= docs_example_line(lines[i], 256, cases[i].label, invoke(module, cases[i].name, cases[i].input, cases[i].count));
    }
    return bad;
}
static int docs_read_line(FILE *file, char *line, int capacity)
{
    if (fgets(line, capacity, file) == NULL) { return 0; }
    line[strcspn(line, "\r\n")] = '\0';
    return 1;
}
static int docs_compare(FILE *file, const char *const expected[4])
{
    char line[1024];
    if (!docs_read_line(file, line, sizeof line) || strcmp(line, "```text") != 0) {
        fprintf(stderr, "XLL docs: expected text block after example marker\n"); return 1;
    }
    for (SIZE_T i = 0; i < 4; ++i) {
        if (!docs_read_line(file, line, sizeof line)) { line[0] = '\0'; }
        if (strcmp(line, expected[i]) != 0) {
            fprintf(stderr, "XLL docs: example line %llu differs\n  document: %s\n  XLL:      %s\n",
                    (unsigned long long)(i + 1), line, expected[i]); return 1;
        }
    }
    if (!docs_read_line(file, line, sizeof line) || strcmp(line, "```") != 0) {
        fprintf(stderr, "XLL docs: extra example line or missing closing fence: %s\n", line); return 1;
    }
    return 0;
}
static int docs_check(HMODULE module)
{
    char expected[4][256] = {{0}};
    if (docs_examples(module, expected)) { fprintf(stderr, "XLL docs: example call failed\n"); return 1; }
    for (SIZE_T i = 0; i < 4; ++i) { puts(expected[i]); }
    FILE *file = fopen("docs/excel-xll.md", "r");
    if (file == NULL) { fprintf(stderr, "XLL docs: missing docs/excel-xll.md\n"); return 1; }
    const char *const lines[] = {expected[0], expected[1], expected[2], expected[3]};
    int seen[sizeof ids / sizeof ids[0]] = {0};
    int markers = 0; int bad = 0; char line[1024];
    while (docs_read_line(file, line, sizeof line)) {
        for (SIZE_T i = 0; i < sizeof ids / sizeof ids[0]; ++i) {
            char cell[128]; (void)snprintf(cell, sizeof cell, "| `%s` |", ids[i]);
            if (strncmp(line, cell, strlen(cell)) == 0) { ++seen[i]; }
        }
        if (strcmp(line, "<!-- expected output of the XLL harness example -->") == 0) {
            ++markers; bad |= docs_compare(file, lines);
        }
    }
    if (ferror(file)) { bad = 1; }
    (void)fclose(file);
    for (SIZE_T i = 0; i < sizeof ids / sizeof ids[0]; ++i) {
        if (seen[i] != 1) { fprintf(stderr, "XLL docs: expected one function table row for %s; found %d\n", ids[i], seen[i]); bad = 1; }
    }
    if (markers != 1) { fprintf(stderr, "XLL docs: expected one example marker; found %d\n", markers); bad = 1; }
    return bad;
}
static double case_expected[] = {1, 2, 3, 4}; static rm_cheb_slice case_input = {case_expected, 4};
static double case_output[256]; static double case_work[66048];
static double case_iv[] = {0, 2, 1, 2, 3, 4}; static double case_at[] = {0, 2, 1, 1, 2, 3, 4}; static double case_bt[] = {0, 2, 0, 2, 1, 2, 3, 4}; static double case_eig[] = {2, 1, 0, 0, 2};
static double case_point[] = {4}; static rm_cheb_interval case_interval = {0, 2};
static XLOPER12 case_a;
#define TEST_binary(name) LOAD(Binary, name, "xll_" #name); if ((name) == NULL) { return; } check(rm_cheb_##name(case_input, case_input, (rm_cheb_slice_mut){case_output, 4}, NULL) == 0); compare((name)(&case_a, &case_a, 4), case_output, 4); check((name)(&case_a, &case_a, 0)->val.err == xlerrNum)
#define TEST_unary(name) LOAD(Unary, name, "xll_" #name); if ((name) == NULL) { return; } SIZE_T name##_len = strcmp(#name, "series_multiply_x") == 0 ? 5U : 4U; check(rm_cheb_##name(case_input, (rm_cheb_slice_mut){case_output, name##_len}, NULL) == 0); compare((name)(&case_a, (double)name##_len), case_output, name##_len); check((name)(&case_a, 0)->val.err == xlerrNum)
/* Given each new UDF, when called with valid inputs, then its C bits match. */
#define VERIFY(name, args, count, call, size) do { check((call) == 0); check(same(invoke(module, #name, args, count), case_output, size, 0)); } while (0)
#define TEST_points(name) VERIFY(name, case_point, 1, rm_cheb_##name((rm_cheb_slice_mut){case_output, 4}, NULL), 4)
#define TEST_work(name) VERIFY(name, case_expected, 4, rm_cheb_##name(case_input, (rm_cheb_slice_mut){case_output, 4}, (rm_cheb_slice_mut){case_work, 8}, NULL), 4)
#define TEST_calculus(name) do { SIZE_T n = strcmp(#name, "integral") == 0 ? 5U : 4U; VERIFY(name, case_iv, 6, rm_cheb_##name(case_interval, case_input, (rm_cheb_slice_mut){case_output, n}, NULL), n); } while (0)
#define TEST_total(name) VERIFY(name, case_iv, 6, rm_cheb_##name(case_interval, case_input, case_output, NULL), 1)
#define TEST_on(name) VERIFY(name, case_at, 7, rm_cheb_##name(case_interval, case_input, 1, case_output, NULL), 1)
#define TEST_eval(name) do { const double args[] = {0, 1, 2, 3, 4}; VERIFY(name, args, 5, rm_cheb_##name(case_input, 0, case_output, NULL), 1); } while (0)
#define TEST_nth(name) VERIFY(name, case_at, 7, rm_cheb_##name(case_interval, case_input, 1, (rm_cheb_slice_mut){case_output, 4}, NULL), 4)
#define TEST_between(name) VERIFY(name, case_bt, 8, rm_cheb_##name(case_interval, case_input, 0, 2, case_output, NULL), 1)
#define TEST_eigen(name) do { double h[] = {1, 0, 0, 2}; VERIFY(name, case_eig, 5, rm_cheb_##name((rm_cheb_slice_mut){h, 4}, 2, (rm_cheb_slice_mut){case_output, 2}, (rm_cheb_slice_mut){case_output + 2, 2}, NULL), 4); } while (0)
#define TEST_root(name) do { SIZE_T n = 0; VERIFY(name, case_iv, 6, rm_cheb_##name(case_interval, case_input, (rm_cheb_slice_mut){case_output, 256}, (rm_cheb_slice_mut){case_work, 66048}, &n, NULL), n); } while (0)
#define TEST_fast(name) do { size_t nw = 0; check(rm_cheb_fast_work_len(4, &nw, NULL) == 0); VERIFY(name, case_expected, 4, rm_cheb_##name(case_input, (rm_cheb_slice_mut){case_output, 4}, (rm_cheb_slice_mut){case_work, nw}, NULL), 4); } while (0)
#define TEST_uncertain(name) do { const double args[] = {4, 1, 2, 3, 4, 0.1}; const double sd[] = {0.1}; VERIFY(name, args, 6, rm_cheb_##name(case_input, (rm_cheb_slice){sd, 1}, (rm_cheb_slice_mut){case_output, 4}, (rm_cheb_slice_mut){case_output + 4, 4}, NULL), 8); } while (0)
#define TEST_ueval(name) do { const double args[] = {0.25, 4, 1, 2, 3, 4, 0.1}; const double sd[] = {0.1}; VERIFY(name, args, 7, rm_cheb_##name(case_input, (rm_cheb_slice){sd, 1}, 0.25, case_output, case_output + 1, NULL), 2); } while (0)
#define TEST_amplitude(name) do { const double args[] = {3, 0.1, 4, 0.1}; VERIFY(name, args, 4, rm_cheb_##name(3, 0.1, 4, 0.1, (rm_cheb_slice_mut){case_output, 4}, NULL), 4); } while (0)
#define TEST_minimax_length(name) do { size_t nw = 0; check(rm_cheb_minimax_work_len(4, &nw, NULL) == 0); case_output[0] = (double)nw; check(same(invoke(module, #name, case_point, 1), case_output, 1, 0)); } while (0)
#define TEST_version(name) check(equals(invoke(module, #name, case_point, 0), rm_cheb_version()))
#define TEST_length(name) do { size_t nw = 0; check(rm_cheb_fast_work_len(4, &nw, NULL) == 0); case_output[0] = (double)nw; check(same(invoke(module, #name, case_point, 1), case_output, 1, 0)); } while (0)
#define TEST_extrema(name) VERIFY(name, case_iv, 6, rm_cheb_##name(case_interval, case_input, (rm_cheb_slice_mut){case_output, 4}, (rm_cheb_slice_mut){case_work, 66048}, NULL), 4)
#define TEST_binwork(name) do { const int quotient = strcmp(#name, "series_quotient") == 0; const double args[] = {4, 4, 1, 2, 3, 4, quotient ? 2.0 : 0.0, 0.5}; const double bad[] = {0, 4, 1, 2, 3, 4, 2.0}; SIZE_T nb = quotient ? 1U : 2U; \
    VERIFY(name, args, 6U + nb, rm_cheb_##name(case_input, (rm_cheb_slice){args + 6, nb}, (rm_cheb_slice_mut){case_output, 4}, (rm_cheb_slice_mut){case_work, 8}, NULL), 4); \
    const XLOPER12 *zero = invoke(module, #name, bad, 7); check(zero != NULL && zero->xltype == xltypeErr && zero->val.err == xlerrNum); } while (0)
#define UDF(name, id, shape, help) static void test_##name(HMODULE module) { TEST_##shape(name); }
#include "udf_list.h"
#undef UDF
/* Given the reference tables of tests/data, when the three series UDFs run, then each result is inside the bound of the Rust test. */
static SIZE_T split_tabs(char *line, char **field, SIZE_T max)
{
    SIZE_T count = 0; field[count++] = line;
    for (char *c = line; *c != '\0' && *c != '\n' && *c != '\r'; ++c) { if (*c == '\t' && count < max) { *c = '\0'; field[count++] = c + 1; } }
    char *end = strpbrk(line, "\r\n"); if (end != NULL) { *end = '\0'; }
    return count;
}
static SIZE_T parse_list(const char *text, double *out, SIZE_T capacity)
{
    SIZE_T n = 0; const char *next = text;
    while (*next != '\0') {
        char *end = NULL;
        if (n >= capacity) { return capacity + 1; }
        out[n++] = strtod(next, &end);
        if (end == next || (*end != ',' && *end != '\0')) { return capacity + 1; }
        next = *end == ',' ? end + 1 : end;
    }
    return n;
}
static int near_to(const double got, const double want, const double bound) { return fabs(got - want) <= bound; }
/* Count the items of one extrema result that are outside the bounds of the row. */
static int extrema_off(const XLOPER12 *got, char *const *f, const double *want)
{
    const double value_bound = strtod(f[7], NULL); const double position_bound = strtod(f[8], NULL);
    const int positions = strcmp(f[9], "True") == 0; int off = 0;
    for (SIZE_T i = 0; i < 4; ++i) {
        const double x = got->val.array.lparray[i].val.num;
        const double bound = i % 2 == 1 ? value_bound : position_bound;
        if ((i % 2 == 1 || positions) && !near_to(x, want[i], bound)) { ++off; fprintf(stderr, "extrema difference: item %llu got %.17g want %.17g\n", (unsigned long long)i, x, want[i]); }
    }
    return off;
}
static int is_error_num(const XLOPER12 *got) { return got != NULL && got->xltype == xltypeErr && got->val.err == xlerrNum; }
/* Run one row of extrema.tsv; returns the number of differences. */
static int extrema_row(T_extrema extrema, char *const *f, SIZE_T *rows)
{
    static double coeffs[4097]; static double want[4]; static XLOPER12 storage[4097];
    const int fault = strchr(f[5], ':') != NULL;
    if (fault && strncmp(f[5], "SliceTooShort", 13) == 0) { return 0; }
    const SIZE_T n = parse_list(f[3], coeffs, 4097); const SIZE_T m = fault ? 4 : parse_list(f[5], want, 4);
    if (n > 4097 || m != 4 || (n == 0 && !fault)) { fprintf(stderr, "extrema row not read: %.40s\n", f[3]); return 1; }
    XLOPER12 series = array(coeffs, n, storage);
    const XLOPER12 *got = extrema(strtod(f[1], NULL), strtod(f[2], NULL), &series);
    ++*rows;
    if (fault) { check(is_error_num(got)); return 0; }
    if (got == NULL || got->xltype != xltypeMulti || got->val.array.columns != 4) { fprintf(stderr, "extrema result shape: %.40s\n", f[3]); return 1; }
    return extrema_off(got, f, want);
}
static int reference_extrema(T_extrema extrema, SIZE_T *rows)
{
    static char line[400000];
    FILE *file = fopen("tests/data/extrema.tsv", "r"); if (file == NULL) { fprintf(stderr, "missing tests/data/extrema.tsv\n"); return 1; }
    int bad = 0;
    while (fgets(line, sizeof line, file) != NULL) {
        char *f[10];
        if (line[0] != '#' && split_tabs(line, f, 10) == 10) { bad += extrema_row(extrema, f, rows); }
    }
    (void)fclose(file); return bad;
}
/* Run one row of quotient_compose.tsv; returns the number of differences. */
static int quotient_row(Binary quotient, Binary compose, char *const *f, SIZE_T *rows)
{
    static double left[4097]; static double right[4097]; static double want[4097]; static XLOPER12 storage_a[4097]; static XLOPER12 storage_b[4097];
    const SIZE_T na = parse_list(f[1], left, 4097); const SIZE_T nb = parse_list(f[2], right, 4097);
    if (na > 4097 || nb > 4097) { return 1; }
    XLOPER12 first = array(left, na, storage_a); XLOPER12 second = array(right, nb, storage_b);
    const XLOPER12 *got = (strcmp(f[0], "series_quotient") == 0 ? quotient : compose)(&first, &second, strtod(f[3], NULL));
    ++*rows;
    if (strcmp(f[4], "error") == 0) {
        if (strcmp(f[5], "InvalidInput") == 0 || strcmp(f[5], "EmptySlice") == 0) { check(is_error_num(got)); }
        return 0;
    }
    const SIZE_T m = parse_list(f[4], want, 4097);
    if (got == NULL || got->xltype != xltypeMulti || (SIZE_T)got->val.array.columns != m) { fprintf(stderr, "%s result shape: n=%s\n", f[0], f[3]); return 1; }
    const double bound = strtod(f[6], NULL) * strtod(f[7], NULL); int off = 0;
    for (SIZE_T i = 0; i < m; ++i) {
        if (!near_to(got->val.array.lparray[i].val.num, want[i], bound)) { ++off; fprintf(stderr, "%s difference: item %llu\n", f[0], (unsigned long long)i); }
    }
    return off;
}
static int reference_quotient(Binary quotient, Binary compose, SIZE_T *rows)
{
    static char line[400000];
    FILE *file = fopen("tests/data/quotient_compose.tsv", "r"); if (file == NULL) { fprintf(stderr, "missing tests/data/quotient_compose.tsv\n"); return 1; }
    int bad = 0;
    while (fgets(line, sizeof line, file) != NULL) {
        char *f[8];
        if (line[0] != '#' && split_tabs(line, f, 8) == 8) { bad += quotient_row(quotient, compose, f, rows); }
    }
    (void)fclose(file); return bad;
}
static int reference(HMODULE module)
{
    LOAD(T_extrema, extrema, "xll_series_extrema"); LOAD(Binary, quotient, "xll_series_quotient"); LOAD(Binary, compose, "xll_series_compose");
    if (extrema == NULL || quotient == NULL || compose == NULL) { return 1; }
    SIZE_T rows = 0; int bad = reference_extrema(extrema, &rows) + reference_quotient(quotient, compose, &rows);
    /* Given an invalid input, when series_extrema runs, then the caller gets #NUM!. */
    const double flat[] = {1, 2, 3}; const double broken[] = {1, __builtin_nan(""), 3}; XLOPER12 storage[3]; XLOPER12 series = array(flat, 3, storage);
    check(extrema(1, -1, &series)->val.err == xlerrNum);
    XLOPER12 nan_series = array(broken, 3, storage); check(extrema(-1, 1, &nan_series)->val.err == xlerrNum);
    printf("XLL reference: %llu rows, %d differences\n", (unsigned long long)rows, bad);
    return bad != 0 || rows < 60;
}
/* Split a tab-separated line in place; returns the field count (at most 8). */
static SIZE_T bary_split_tabs(char *line, char **fields)
{
    SIZE_T count = 0; char *cursor = line;
    while (count < 8) {
        fields[count++] = cursor;
        char *tab = strchr(cursor, '\t');
        if (tab == NULL) { break; }
        *tab = '\0'; cursor = tab + 1;
    }
    return count;
}
/* Parse "token,oracle,unit,k" in place; returns 1 when all four parts exist. */
static int parse_query(const char *query, double *oracle, double *unit, double *k)
{
    char *end = NULL; double out[3];
    for (int i = 0; i < 3; ++i) {
        char *comma = strchr(query, ',');
        if (comma == NULL) { return 0; }
        query = comma + 1;
        out[i] = strtod(query, &end);
        if (end == query) { return 0; }
    }
    *oracle = out[0]; *unit = out[1]; *k = out[2];
    return 1;
}
/* Run one query against one UDF; returns 1 when the slope is outside the bound. */
static int query_is_bad(HMODULE module, int kind, const char *query, const double *nodes, const double *values, SIZE_T n)
{
    static double args[4098]; double oracle = 0; double unit = 0; double k = 0;
    if (!parse_query(query, &oracle, &unit, &k)) { return -1; }
    args[0] = query[0] == 'n' ? nodes[strtoull(query + 1, NULL, 10)] : strtod(query, NULL);
    for (SIZE_T i = 0; i < n; ++i) { args[1 + i] = values[i]; }
    const XLOPER12 *got = invoke(module, kind == 0 ? "barycentric_derivative" : "barycentric_derivative_first", args, n + 1);
    return (got == NULL || got->xltype != xltypeNum || !(fabs(got->val.num - oracle) <= unit * k)) ? 1 : 0;
}
/* Run every query of one field pair; counts rows and bad rows. */
static void run_kind(HMODULE module, int kind, char *list, char *queries, SIZE_T *rows, int *bad)
{
    static double values[4097]; static double nodes[4097]; SIZE_T n = 0; char *save = NULL;
    for (const char *item = strtok(list, ","); item != NULL && n < 4097; item = strtok(NULL, ",")) { values[n++] = strtod(item, NULL); }
    check((kind == 0 ? rm_cheb_chebyshev_points_second((rm_cheb_slice_mut){nodes, n}, NULL) : rm_cheb_chebyshev_points_first((rm_cheb_slice_mut){nodes, n}, NULL)) == 0);
    for (const char *query = strtok_r(queries, ";\n", &save); query != NULL; query = strtok_r(NULL, ";\n", &save)) {
        int state = query_is_bad(module, kind, query, nodes, values, n);
        if (state < 0) { continue; }
        *bad += state; ++*rows;
    }
}
/* Given tests/data/bary_derivative.tsv, when the UDFs run, then each slope is within the bound of the Rust test. */
static int reference_derivative(HMODULE module)
{
    FILE *file = fopen("tests/data/bary_derivative.tsv", "r");
    if (file == NULL) { fprintf(stderr, "missing tests/data/bary_derivative.tsv\n"); return 1; }
    static char line[200000];
    SIZE_T rows = 0; int bad = 0;
    while (fgets(line, sizeof line, file) != NULL) {
        char *fields[8]; SIZE_T count = 0;
        if (line[0] == '#' || strncmp(line, "barycentric_derivative\t", 23) != 0) { continue; }
        count = bary_split_tabs(line, fields);
        if (count < 6) { continue; }
        run_kind(module, 0, fields[2], fields[3], &rows, &bad);
        run_kind(module, 1, fields[4], fields[5], &rows, &bad);
    }
    (void)fclose(file);
    if (rows < 150 || bad != 0) { fprintf(stderr, "XLL slope reference: %llu rows, %d outside the bound\n", (unsigned long long)rows, bad); return 1; }
    return 0;
}
/* Given invalid sizes and interval ends, when called, then UDFs return numeric errors. */
static void check_edges(HMODULE module)
{
    LOAD(T_points, points, "xll_chebyshev_points_first"); LOAD(T_nth, nth, "xll_derivative_n");
    LOAD(T_calculus, integral, "xll_integral"); LOAD(T_eigen, eigen, "xll_hessenberg_eigenvalues");
    LOAD(T_between, between, "xll_integral_between");
    if (points == NULL || nth == NULL || integral == NULL || eigen == NULL || between == NULL) { return; }
    check(points(0)->val.err == xlerrNum); check(points(1.5)->val.err == xlerrNum); check(points(4098)->val.err == xlerrNum);
    check(nth(0, 2, &case_a, -1, 4)->val.err == xlerrNum); check(nth(0, 2, &case_a, 1.5, 4)->val.err == xlerrNum);
    check(same(nth(0, 2, &case_a, 0, 4), case_expected, 4, 0));
    check(integral(0, 2, &case_a, 4)->val.err == xlerrNum); check(integral(2, 0, &case_a, 5)->val.err == xlerrNum);
    check(eigen(&case_a, 3)->val.err == xlerrNum); check(eigen(&case_a, 257)->val.err == xlerrNum);
    check(rm_cheb_integral_between(case_interval, case_input, 2, 0, case_output, NULL) == 0);
    check(same(between(0, 2, &case_a, 2, 0), case_output, 1, 0));
}
#include "gaps.h"
int main(int argc, char **argv)
{
    wchar_t path[1024];
    if (argc < 2 || MultiByteToWideChar(CP_UTF8, 0, argv[1], -1, path, 1024) == 0) { return 2; }
    HMODULE module = LoadLibraryW(path);
    if (module == NULL) { fprintf(stderr, "XLL load failed: %lu\n", GetLastError()); return 2; }
    LOAD(Lifecycle, open_xll, "xlAutoOpen"); LOAD(Lifecycle, close_xll, "xlAutoClose");
    LOAD(Manager, manager, "xlAddInManagerInfo12");
    if (open_xll == NULL || close_xll == NULL || manager == NULL) { return 1; }
    check(open_xll() == 1);
    check(sizeof ids / sizeof ids[0] == 43);
    check_registration();
    failures += docs_check(module);
    failures += gap_functions(module);
    failures += coverage(module);
    if (argc < 3) { return 2; }
    failures += replay(module, argv[2]);
    failures += reference(module);
    failures += reference_derivative(module);
    XLOPER12 cells[4] = {{.val.num = 1, .xltype = xltypeNum}, {.val.num = 2, .xltype = xltypeNum}, {.val.num = 3, .xltype = xltypeNum}, {.val.num = 4, .xltype = xltypeNum}};
    XLOPER12 a = {.val.array = {cells, 2, 2}, .xltype = xltypeMulti};
    XLOPER12 query = {.val.num = 1, .xltype = xltypeNum};
    check(manager(&query)->xltype == xltypeStr);
    case_a = a;
    check_edges(module);
#define UDF(name, id, shape, help) test_##name(module);
#include "udf_list.h"
#undef UDF
    LOAD(Binary, series_add, "xll_series_add"); LOAD(Unary, series_from_monomial, "xll_series_from_monomial"); LOAD(Unary, series_multiply_x, "xll_series_multiply_x");
    if (series_add == NULL || series_from_monomial == NULL || series_multiply_x == NULL) { return 1; }
    check(series_add(&a, &a, 3)->xltype == xltypeErr);
    check(series_add(&a, &a, 1.5)->val.err == xlerrNum);
    check(series_add(&a, &a, 4098)->val.err == xlerrNum);
    check(series_from_monomial(NULL, 4)->val.err == xlerrValue);
    check(series_multiply_x(&a, 4)->val.err == xlerrNum);
    check(series_from_monomial(&a, 3)->val.err == xlerrNum);
    fail_coerce = 1; check(series_from_monomial(&a, 4)->val.err == xlerrValue); fail_coerce = 0;
    a.val.array.rows = -1; check(series_from_monomial(&a, 4)->val.err == xlerrNum); a.val.array.rows = 2;
    XLOPER12 badcell = {.xltype = xltypeStr};
    XLOPER12 badarray = {.val.array = {&badcell, 1, 1}, .xltype = xltypeMulti};
    check(series_add(&badarray, &a, 4)->val.err == xlerrValue);
    fail_register = 1; check(open_xll() == 0);
    check(frees > 0 && close_xll() == 1);
    check(FreeLibrary(module) != 0);
    printf("XLL: 43 registrations, 27 legacy UDF bit comparisons, error checks; failures=%d\n", failures);
    return failures == 0 ? 0 : 1;
}
