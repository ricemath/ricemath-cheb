/* Copyright (c) 2026 Kevin J. Rice */
#include "xll_abi.h"
#include "ricemath_cheb.h"
#include <windows.h> // NOLINT(misc-include-cleaner): MinGW headers need the Windows base declarations.
#include <minwindef.h>
#include <libloaderapi.h>
#include <stddef.h>
#include <stdint.h>
#include <math.h>
#include <float.h>
#include <string.h>

static ExcelCallback excel;
static _Thread_local XLOPER12 result, cells[4098];
static _Thread_local double values[4098];
typedef int32_t (*BinaryCore)(rm_cheb_slice, rm_cheb_slice, rm_cheb_slice_mut, rm_cheb_error_detail *);
typedef int32_t (*UnaryCore)(rm_cheb_slice, rm_cheb_slice_mut, rm_cheb_error_detail *);
static XLOPER12 *error(int code) { result.xltype = xltypeErr; result.val.err = code; return &result; }
static int read_array(XLOPER12 *arg, double *out, size_t *len)
{
    XLOPER12 coerced = {0}; XLOPER12 type = {.val.w = xltypeMulti, .xltype = xltypeInt};
    XLOPER12 *args[] = {arg, &type};
    if (arg == NULL || excel == NULL || excel(xlCoerce, 2, args, &coerced) != xlretSuccess) { return xlerrValue; }
    int code = xlerrNum;
    if ((coerced.xltype & 0xFFFU) == xltypeMulti && coerced.val.array.rows > 0 && coerced.val.array.columns > 0) {
        size_t rows = (size_t)coerced.val.array.rows; size_t columns = (size_t)coerced.val.array.columns;
        if (rows <= 4097 && columns <= 4097 / rows && coerced.val.array.lparray != NULL) {
            *len = rows * columns; code = 0;
            for (size_t i = 0; i < *len; ++i) {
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
static XLOPER12 *finish(int32_t status, size_t len)
{
    if (status != RM_CHEB_OK) {
        int32_t kind = rm_cheb_error_kind(status);
        return error(kind >= RM_CHEB_INVALID_INPUT && kind <= RM_CHEB_NO_CONVERGENCE ? xlerrNum : xlerrValue);
    }
    for (size_t i = 0; i < len; ++i) { cells[i].xltype = xltypeNum; cells[i].val.num = values[i]; }
    result.xltype = xltypeMulti;
    result.val.array.lparray = cells; result.val.array.rows = 1; result.val.array.columns = (int32_t)len;
    return &result;
}
static int valid_length(double len, double max) { return len >= 1 && len <= max && floor(len) == len; }
static XLOPER12 *binary(BinaryCore core, XLOPER12 *a, XLOPER12 *b, double count)
{
    if (!valid_length(count, 4097)) { return error(xlerrNum); }
    double left[4097]; double right[4097]; size_t na = 0; size_t nb = 0;
    int code = read_array(a, left, &na);
    if (code == 0) { code = read_array(b, right, &nb); }
    if (code != 0) { return error(code); }
    return finish(core((rm_cheb_slice){left, na}, (rm_cheb_slice){right, nb}, (rm_cheb_slice_mut){values, (size_t)count}, NULL), (size_t)count);
}
static XLOPER12 *unary(UnaryCore core, XLOPER12 *a, double count)
{
    if (!valid_length(count, core == rm_cheb_series_multiply_x ? 4098 : 4097)) { return error(xlerrNum); }
    double input[4097]; size_t len = 0;
    int code = read_array(a, input, &len);
    if (code != 0) { return error(code); }
    return finish(core((rm_cheb_slice){input, len}, (rm_cheb_slice_mut){values, (size_t)count}, NULL), (size_t)count);
}
#define DECL_binary(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(XLOPER12 *a, XLOPER12 *b, double count)
#define DECL_unary(name) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(XLOPER12 *a, double count)
#define CALL_binary(name) binary(rm_cheb_##name, a, b, count)
#define CALL_unary(name) unary(rm_cheb_##name, a, count)
#define UDF(name, id, shape, help) DECL_##shape(name); DECL_##shape(name) { return CALL_##shape(name); }
#include "udf_list.h"
#undef UDF
static XLOPER12 text(XCHAR *buffer, const char *source)
{
    size_t len = strlen(source);
    if (len > 255) { len = 255; }
    buffer[0] = (XCHAR)len;
    for (size_t i = 0; i < len; ++i) { buffer[i + 1] = (XCHAR)(unsigned char)source[i]; }
    return (XLOPER12){.val.str = buffer, .xltype = xltypeStr};
}
static int register_udf(const XLOPER12 *module, const char *procedure, const char *type, const char *name, const char *arguments, const char *help)
{
    XCHAR buffers[11][256];
    int arity = strcmp(type, "QQQB$") == 0 ? 3 : 2;
    const char *strings[] = {procedure, type, name, arguments, "ricemath cheb", "", "", help,
        "Coefficients in input units; 1 to 4097 finite values, row by row.", arity == 3 ? "Chebyshev coefficients, c_0 first; 1 to 4097 finite values." : "Coefficient count; a checked integer with the required length.", "Coefficient count; integer in 1 to 4097, with the required length."};
    XLOPER12 fields[13] = {0}; XLOPER12 *args[13];
    fields[0] = *module; fields[5] = (XLOPER12){.val.num = 1, .xltype = xltypeNum};
    size_t source = 0;
    for (size_t i = 0; i < 13; ++i) {
        if (i != 0 && i != 5) { fields[i] = text(buffers[source], strings[source]); ++source; }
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
#define UDF(name, id, shape, help) if (!register_udf(&module, "xll_" #name, TYPE_##shape, "CHEB." #id, ARGS_##shape, help)) { ok = 0; }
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
