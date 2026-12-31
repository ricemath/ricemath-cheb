/* Copyright (c) 2026 Kevin J. Rice */
#include "xll_abi.h"
#include "ricemath_cheb.h"
#include <minwindef.h>
#include <libloaderapi.h>
#include <basetsd.h>
#include <stdint.h>
#include <math.h>
#include <float.h>
#include <string.h>

static ExcelCallback excel;
static _Thread_local XLOPER12 result, cells[8194];
static _Thread_local double values[8194], scratch[262144];
typedef int32_t (*BinaryCore)(rm_cheb_slice, rm_cheb_slice, rm_cheb_slice_mut, rm_cheb_error_detail *);
typedef int32_t (*UnaryCore)(rm_cheb_slice, rm_cheb_slice_mut, rm_cheb_error_detail *);
static XLOPER12 *error(int code) { result.xltype = xltypeErr; result.val.err = code; return &result; }
static int read_array(XLOPER12 *arg, double *out, SIZE_T *len, SIZE_T capacity)
{
    XLOPER12 coerced = {0}; XLOPER12 type = {.val.w = xltypeMulti, .xltype = xltypeInt};
    XLOPER12 *args[] = {arg, &type};
    if (arg == NULL || excel == NULL || excel(xlCoerce, 2, args, &coerced) != xlretSuccess) { return xlerrValue; }
    int code = xlerrNum;
    if ((coerced.xltype & 0xFFFU) == xltypeMulti && coerced.val.array.rows > 0 && coerced.val.array.columns > 0) {
        SIZE_T rows = (SIZE_T)coerced.val.array.rows; SIZE_T columns = (SIZE_T)coerced.val.array.columns;
        if (rows <= capacity && columns <= capacity / rows && coerced.val.array.lparray != NULL) {
            *len = rows * columns; code = 0;
            for (SIZE_T i = 0; i < *len; ++i) {
                const XLOPER12 *cell = &coerced.val.array.lparray[i];
                if (cell->xltype != xltypeNum) { code = xlerrValue; break; }
                if (!(cell->val.num >= -DBL_MAX && cell->val.num <= DBL_MAX)) { code = xlerrNum; break; }
                out[i] = cell->val.num;
            }
        }
    } else if ((coerced.xltype & 0xFFFU) != xltypeMulti) { code = xlerrValue; }
    XLOPER12 *release[] = {&coerced};
    (void)excel(xlFree, 1, release, NULL);
    return code;
}
static XLOPER12 *finish(int32_t status, SIZE_T len)
{
    if (status != RM_CHEB_OK) {
        int32_t kind = rm_cheb_error_kind(status);
        return error(kind >= RM_CHEB_INVALID_INPUT && kind <= RM_CHEB_NO_CONVERGENCE ? xlerrNum : xlerrValue);
    }
    for (SIZE_T i = 0; i < len; ++i) { cells[i].xltype = xltypeNum; cells[i].val.num = values[i]; }
    result.xltype = xltypeMulti;
    result.val.array.lparray = cells; result.val.array.rows = 1; result.val.array.columns = (int32_t)len;
    return &result;
}
static int valid_length(double len, double max) { return len >= 1 && len <= max && floor(len) == len; }
static XLOPER12 *binary(BinaryCore core, XLOPER12 *a, XLOPER12 *b, double count)
{
    if (!valid_length(count, 4097)) { return error(xlerrNum); }
    double left[4097]; double right[4097]; SIZE_T na = 0; SIZE_T nb = 0;
    int code = read_array(a, left, &na, 4097);
    if (code == 0) { code = read_array(b, right, &nb, 4097); }
    if (code != 0) { return error(code); }
    return finish(core((rm_cheb_slice){left, na}, (rm_cheb_slice){right, nb}, (rm_cheb_slice_mut){values, (SIZE_T)count}, NULL), (SIZE_T)count);
}
static XLOPER12 *unary(UnaryCore core, XLOPER12 *a, double count)
{
    if (!valid_length(count, core == rm_cheb_series_multiply_x ? 4098 : 4097)) { return error(xlerrNum); }
    double input[4097]; SIZE_T len = 0;
    int code = read_array(a, input, &len, 4097);
    if (code != 0) { return error(code); }
    return finish(core((rm_cheb_slice){input, len}, (rm_cheb_slice_mut){values, (SIZE_T)count}, NULL), (SIZE_T)count);
}
static XLOPER12 *scalar(int32_t status)
{
    XLOPER12 *out = finish(status, 1);
    if (status == 0) { out->xltype = xltypeNum; out->val.num = values[0]; }
    return out;
}
typedef int32_t (*PointsCore)(rm_cheb_slice_mut, rm_cheb_error_detail *);
typedef int32_t (*EvalCore)(rm_cheb_slice, double, double *, rm_cheb_error_detail *);
typedef int32_t (*OnCore)(rm_cheb_interval, rm_cheb_slice, double, double *, rm_cheb_error_detail *);
typedef int32_t (*CalculusCore)(rm_cheb_interval, rm_cheb_slice, rm_cheb_slice_mut, rm_cheb_error_detail *);
typedef int32_t (*TotalCore)(rm_cheb_interval, rm_cheb_slice, double *, rm_cheb_error_detail *);
#define INPUT double input[4097]; SIZE_T len = 0; int code = read_array(a, input, &len, 4097); if (code != 0) { return error(code); } rm_cheb_slice in = {input, len}
#define OUTPUT if (!valid_length(count, 4098)) { return error(xlerrNum); } rm_cheb_slice_mut out = {values, (SIZE_T)count}
static XLOPER12 *points(PointsCore core, double count) { OUTPUT; return finish(core(out, NULL), out.len); }
static XLOPER12 *evaluate(EvalCore core, XLOPER12 *a, double x) { INPUT; return scalar(core(in, x, values, NULL)); }
static XLOPER12 *on(OnCore core, double lo, double hi, XLOPER12 *a, double x) { INPUT; return scalar(core((rm_cheb_interval){lo, hi}, in, x, values, NULL)); }
static XLOPER12 *calculus(CalculusCore core, double lo, double hi, XLOPER12 *a, double count) { OUTPUT; INPUT; return finish(core((rm_cheb_interval){lo, hi}, in, out, NULL), out.len); }
static XLOPER12 *total(TotalCore core, double lo, double hi, XLOPER12 *a) { INPUT; return scalar(core((rm_cheb_interval){lo, hi}, in, values, NULL)); }
static XLOPER12 *work(XLOPER12 *a, double count) { OUTPUT; INPUT; return finish(rm_cheb_series_to_monomial(in, out, (rm_cheb_slice_mut){scratch, 8194}, NULL), out.len); }
static XLOPER12 *nth(double lo, double hi, XLOPER12 *a, double order, double count)
{
    if (!(order >= 0 && order <= 4294967295.0 && floor(order) == order)) { return error(xlerrNum); }
    OUTPUT; INPUT; return finish(rm_cheb_derivative_n((rm_cheb_interval){lo, hi}, in, (SIZE_T)order, out, NULL), out.len);
}
static XLOPER12 *between(double lo, double hi, XLOPER12 *a, double u, double v) { INPUT; return scalar(rm_cheb_integral_between((rm_cheb_interval){lo, hi}, in, u, v, values, NULL)); }
static XLOPER12 *root(double lo, double hi, XLOPER12 *a, double count)
{
    OUTPUT; INPUT; SIZE_T found = 0;
    int32_t status = rm_cheb_roots((rm_cheb_interval){lo, hi}, in, out, (rm_cheb_slice_mut){scratch, 66048}, &found, NULL);
    return finish(status, found);
}
static XLOPER12 *eigen(XLOPER12 *a, double count)
{
    if (!valid_length(count, 256)) { return error(xlerrNum); }
    static _Thread_local double matrix[65536]; SIZE_T len = 0;
    int code = read_array(a, matrix, &len, 65536); if (code != 0) { return error(code); }
    SIZE_T n = (SIZE_T)count;
    return finish(rm_cheb_hessenberg_eigenvalues((rm_cheb_slice_mut){matrix, len}, n, (rm_cheb_slice_mut){values, n}, (rm_cheb_slice_mut){values + n, n}, NULL), 2 * n);
}
typedef int32_t (*FastCore)(rm_cheb_slice, rm_cheb_slice_mut, rm_cheb_slice_mut, rm_cheb_error_detail *);
typedef int32_t (*UncertainCore)(rm_cheb_slice, rm_cheb_slice, rm_cheb_slice_mut, rm_cheb_slice_mut, rm_cheb_error_detail *);
static XLOPER12 *fast(FastCore core, XLOPER12 *a, double count)
{
    OUTPUT; INPUT; size_t nw = 0;
    int32_t status = rm_cheb_fast_work_len(len, &nw, NULL);
    if (status != 0) { return finish(status, 0); }
    return finish(core(in, out, (rm_cheb_slice_mut){scratch, nw}, NULL), out.len);
}
static XLOPER12 *uncertain(UncertainCore core, XLOPER12 *a, XLOPER12 *b, double count)
{
    if (!valid_length(count, 4097)) { return error(xlerrNum); }
    INPUT; double sigma[4097]; SIZE_T ns = 0;
    int code_s = read_array(b, sigma, &ns, 4097);
    if (code_s != 0) { return error(code_s); }
    SIZE_T n = (SIZE_T)count;
    return finish(core(in, (rm_cheb_slice){sigma, ns}, (rm_cheb_slice_mut){values, n}, (rm_cheb_slice_mut){values + n, n}, NULL), 2 * n);
}
static XLOPER12 *ueval(XLOPER12 *a, XLOPER12 *b, double x)
{
    INPUT; double sigma[4097]; SIZE_T ns = 0;
    int code_s = read_array(b, sigma, &ns, 4097);
    if (code_s != 0) { return error(code_s); }
    return finish(rm_cheb_eval_series_u(in, (rm_cheb_slice){sigma, ns}, x, values, values + 1, NULL), 2);
}
typedef int32_t (*WorkCore)(rm_cheb_slice, rm_cheb_slice, rm_cheb_slice_mut, rm_cheb_slice_mut, rm_cheb_error_detail *);
static XLOPER12 *binwork(WorkCore core, XLOPER12 *a, XLOPER12 *b, double count)
{
    if (!valid_length(count, 4097)) { return error(xlerrNum); }
    double left[4097]; double right[4097]; SIZE_T na = 0; SIZE_T nb = 0;
    int code = read_array(a, left, &na, 4097);
    if (code == 0) { code = read_array(b, right, &nb, 4097); }
    if (code != 0) { return error(code); }
    return finish(core((rm_cheb_slice){left, na}, (rm_cheb_slice){right, nb}, (rm_cheb_slice_mut){values, (SIZE_T)count}, (rm_cheb_slice_mut){scratch, 8194}, NULL), (SIZE_T)count);
}
static XLOPER12 *extrema(double lo, double hi, XLOPER12 *a)
{
    INPUT;
    return finish(rm_cheb_series_extrema((rm_cheb_interval){lo, hi}, in, (rm_cheb_slice_mut){values, 4}, (rm_cheb_slice_mut){scratch, 262144}, NULL), 4);
}
static XLOPER12 *amplitude(double re, double rs, double im, double is)
{
    return finish(rm_cheb_amplitude_phase(re, rs, im, is, (rm_cheb_slice_mut){values, 4}, NULL), 4);
}
static XLOPER12 *length(double n)
{
    if (!valid_length(n, 16777216)) { return error(xlerrNum); }
    size_t nw = 0; int32_t status = rm_cheb_fast_work_len((size_t)n, &nw, NULL);
    values[0] = (double)nw; return scalar(status);
}
static XLOPER12 *minimax_length(double degree)
{
    if (!(degree >= 0 && degree <= 256 && floor(degree) == degree)) { return error(xlerrNum); }
    size_t nw = 0; int32_t status = rm_cheb_minimax_work_len((size_t)degree, &nw, NULL);
    values[0] = (double)nw; return scalar(status);
}
static XLOPER12 text(XCHAR *buffer, const char *source);
static XLOPER12 *version(void)
{
    static _Thread_local XCHAR buffer[256];
    result = text(buffer, rm_cheb_version()); return &result;
}
#define DECL_minimax_length(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double degree)
#define CALL_minimax_length(name) minimax_length(degree)
#define TYPE_minimax_length "QB$"
#define ARGS_minimax_length "degree"
#define DECL_version(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(void)
#define CALL_version(name) version()
#define TYPE_version "Q$"
#define ARGS_version ""
#define DECL_fast(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(XLOPER12 *a, double count)
#define CALL_fast(name) fast(rm_cheb_##name, a, count)
#define TYPE_fast "QQB$"
#define ARGS_fast "values,out"
#define DECL_uncertain(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(XLOPER12 *a, XLOPER12 *b, double count)
#define CALL_uncertain(name) uncertain(rm_cheb_##name, a, b, count)
#define TYPE_uncertain "QQQB$"
#define ARGS_uncertain "values,std_dev,out"
#define DECL_ueval(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(XLOPER12 *a, XLOPER12 *b, double x)
#define CALL_ueval(name) ueval(a, b, x)
#define TYPE_ueval "QQQB$"
#define ARGS_ueval "coeffs,std_dev,x"
#define DECL_binwork(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(XLOPER12 *a, XLOPER12 *b, double count)
#define CALL_binwork(name) binwork(rm_cheb_##name, a, b, count)
#define TYPE_binwork "QQQB$"
#define ARGS_binwork "a,b,out"
#define DECL_extrema(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double lo, double hi, XLOPER12 *a)
#define CALL_extrema(name) extrema(lo, hi, a)
#define TYPE_extrema "QBBQ$"
#define ARGS_extrema "a,b,coeffs"
#define DECL_amplitude(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double re, double rs, double im, double is)
#define CALL_amplitude(name) amplitude(re, rs, im, is)
#define TYPE_amplitude "QBBBB$"
#define ARGS_amplitude "re,re_std,im,im_std"
#define DECL_length(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double n)
#define CALL_length(name) length(n)
#define TYPE_length "QB$"
#define ARGS_length "n"
#define DECL_binary(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(XLOPER12 *a, XLOPER12 *b, double count)
#define DECL_unary(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(XLOPER12 *a, double count)
#define CALL_binary(name) binary(rm_cheb_##name, a, b, count)
#define CALL_unary(name) unary(rm_cheb_##name, a, count)
#define DECL_work(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(XLOPER12 *a, double count)
#define CALL_work(name) work(a, count)
#define TYPE_work "QQB$"
#define ARGS_work "coeffs,out"
#define DECL_points(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double count)
#define CALL_points(name) points(rm_cheb_##name, count)
#define TYPE_points "QB$"
#define ARGS_points "out"
#define DECL_eval(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(XLOPER12 *a, double x)
#define CALL_eval(name) evaluate(rm_cheb_##name, a, x)
#define TYPE_eval "QQB$"
#define ARGS_eval "coeffs,x"
#define DECL_on(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double lo, double hi, XLOPER12 *a, double x)
#define CALL_on(name) on(rm_cheb_##name, lo, hi, a, x)
#define TYPE_on "QBBQB$"
#define ARGS_on "a,b,coeffs,t"
#define DECL_calculus(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double lo, double hi, XLOPER12 *a, double count)
#define CALL_calculus(name) calculus(rm_cheb_##name, lo, hi, a, count)
#define TYPE_calculus "QBBQB$"
#define ARGS_calculus "a,b,coeffs,out"
#define DECL_total(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double lo, double hi, XLOPER12 *a)
#define CALL_total(name) total(rm_cheb_##name, lo, hi, a)
#define TYPE_total "QBBQ$"
#define ARGS_total "a,b,coeffs"
#define DECL_nth(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double lo, double hi, XLOPER12 *a, double order, double count)
#define CALL_nth(name) nth(lo, hi, a, order, count)
#define TYPE_nth "QBBQBB$"
#define ARGS_nth "a,b,coeffs,m,out"
#define DECL_between(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double lo, double hi, XLOPER12 *a, double u, double v)
#define CALL_between(name) between(lo, hi, a, u, v)
#define TYPE_between "QBBQBB$"
#define ARGS_between "a,b,coeffs,u,v"
#define DECL_root(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(double lo, double hi, XLOPER12 *a, double count)
#define CALL_root(name) root(lo, hi, a, count)
#define TYPE_root "QBBQB$"
#define ARGS_root "a,b,coeffs,out"
#define DECL_eigen(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(XLOPER12 *a, double count)
#define CALL_eigen(name) eigen(a, count)
#define TYPE_eigen "QQB$"
#define ARGS_eigen "h,n"
#define UDF(name, id, shape, help) DECL_##shape(name); DECL_##shape(name) { return CALL_##shape(name); }
#include "udf_list.h"
#undef UDF
static XLOPER12 text(XCHAR *buffer, const char *source)
{
    SIZE_T len = strlen(source);
    if (len > 255) { len = 255; }
    buffer[0] = (XCHAR)len;
    for (SIZE_T i = 0; i < len; ++i) { buffer[i + 1] = (XCHAR)(unsigned char)source[i]; }
    return (XLOPER12){.val.str = buffer, .xltype = xltypeStr};
}
static int register_udf(const XLOPER12 *module, const char *procedure, const char *type, const char *name, const char *arguments, const char *help)
{
    XCHAR buffers[13][256];
    int arity = (int)strlen(type) - 2;
    const char *strings[] = {procedure, type, name, arguments, "ricemath cheb", "", "", help};
    XLOPER12 fields[15] = {0}; XLOPER12 *args[15];
    fields[0] = *module; fields[5] = (XLOPER12){.val.num = 1, .xltype = xltypeNum};
    SIZE_T source = 0;
    for (SIZE_T i = 0; i < 10U + (SIZE_T)arity; ++i) {
        if (i != 0 && i != 5) { fields[i] = text(buffers[source], source < 8 ? strings[source] : "See function help for units and length rules."); ++source; }
        args[i] = &fields[i];
    }
    XLOPER12 registered = {0};
    return excel(xlfRegister, 10 + arity, args, &registered) == xlretSuccess && registered.xltype == xltypeNum;
}
__declspec(dllexport) int WINAPI xlAutoOpen(void);
int WINAPI xlAutoOpen(void)
{
    FARPROC address = GetProcAddress(GetModuleHandleW(NULL), "MdCallBack12");
    _Static_assert(sizeof address == sizeof excel, "callback pointer size");
    memcpy((void *)&excel, (const void *)&address, sizeof excel);
    if (excel == NULL) { return 0; }
    XLOPER12 module = {0};
    if (excel(xlGetName, 0, NULL, &module) != xlretSuccess) { return 0; }
    int ok = 1;
#define TYPE_binary "QQQB$"
#define TYPE_unary "QQB$"
#define ARGS_binary "a,b,out"
#define ARGS_unary "a,out"
#define UDF(name, id, shape, help) ok &= register_udf(&module, "xll_" #name, TYPE_##shape, "CHEB." #id, ARGS_##shape, help);
#include "udf_list.h"
#undef UDF
    XLOPER12 *release[] = {&module}; (void)excel(xlFree, 1, release, NULL);
    return ok;
}
__declspec(dllexport) int WINAPI xlAutoClose(void);
int WINAPI xlAutoClose(void) { return 1; }
__declspec(dllexport) XLOPER12 *WINAPI xlAddInManagerInfo12(const XLOPER12 *action);
XLOPER12 *WINAPI xlAddInManagerInfo12(const XLOPER12 *action)
{
    static _Thread_local XCHAR buffer[256];
    if (action == NULL || action->xltype != xltypeNum || action->val.num != 1) { return error(xlerrValue); }
    result = text(buffer, "ricemath cheb"); return &result;
}
