/* Copyright (c) 2026 Kevin J. Rice. Own declarations; 64-bit Windows only. */
#ifndef RICEMATH_XLL_ABI_H
#define RICEMATH_XLL_ABI_H
#include <windows.h>
#include <stddef.h>
#include <stdint.h>
#if !defined(_WIN64)
#error This XLL needs 64-bit Windows.
#endif
typedef uint16_t XCHAR;
typedef struct XLOPER12 XLOPER12;
struct XLOPER12 {
    union {
        double num;
        XCHAR *str;
        int32_t err, w;
        struct { XLOPER12 *lparray; int32_t rows, columns; } array;
        unsigned char reserved[24];
    } val;
    uint32_t xltype;
};
/* The largest ABI union arm has 24 bytes. The type takes 4 bytes.
 * Eight-byte alignment adds 4 trailing bytes: total 32, type offset 24. */
_Static_assert(sizeof(XCHAR) == 2 && sizeof(void *) == 8, "64-bit Excel ABI");
_Static_assert(sizeof(XLOPER12) == 32, "XLOPER12 size");
_Static_assert(offsetof(XLOPER12, xltype) == 24, "XLOPER12 type offset");
enum { xltypeNum = 1, xltypeStr = 2, xltypeErr = 16, xltypeMulti = 64,
       xltypeInt = 2048, xlerrValue = 15, xlerrNum = 36, xlretSuccess = 0,
       xlSpecial = 0x4000, xlFree = xlSpecial, xlCoerce = xlSpecial | 2,
       xlGetName = xlSpecial | 9, xlfRegister = 149 };
typedef int (WINAPI *ExcelCallback)(int, int, XLOPER12 **, XLOPER12 *);
#endif
