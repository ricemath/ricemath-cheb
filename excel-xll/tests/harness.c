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

static int failures, registrations[64], frees;
static int fail_register, fail_coerce;
static const char *const ids[] = {
#define UDF(name, id, shape, help) "CHEB." #id,
#include "udf_list.h"
#undef UDF
};
static const char *const types[] = {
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
#include "replay.c" // NOLINT(bugprone-suspicious-include): The fixed gate compiles only the harness translation unit.
#define XLL_DOC_TEST "docs.c"
#include XLL_DOC_TEST
#undef XLL_DOC_TEST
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
#define UDF(name, id, shape, help) static void test_##name(HMODULE module) { TEST_##shape(name); }
#include "udf_list.h"
#undef UDF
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
    check(sizeof ids / sizeof ids[0] == 27);
    check_registration();
    failures += docs_check(module);
    failures += coverage(module);
    if (argc < 3) { return 2; }
    failures += replay(module, argv[2]);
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
    printf("XLL: 27 registrations, 27 UDF bit comparisons, error checks; failures=%d\n", failures);
    return failures == 0 ? 0 : 1;
}
