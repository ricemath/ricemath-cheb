/* MEX gateway of the ricemath.cheb functions over the C library. */
#include <stdio.h>
#include <math.h>
#include <string.h>
#include "mex.h"
#include "ricemath_cheb.h"
typedef struct {
    double iv[2];
    void *v[2];
    size_t nv[2];
    double x[4];
    size_t z[2], nout, nw, *count;
    void *work, *imag, *ctx, *ctx2;
} rm_args;
typedef struct {
    const char *name;
    const char *sig;
    int mode;
    int32_t (*fd)(const rm_args *, void *, rm_cheb_error_detail *);
    int32_t (*ff)(const rm_args *, void *, rm_cheb_error_detail *);
} rm_entry;
static double callback_value(double t, void *ctx, int single)
{
    mxArray *result = NULL;
    mxArray *arg = mxCreateNumericMatrix(1, 1, single ? mxSINGLE_CLASS : mxDOUBLE_CLASS, mxREAL);
    if (single) { *((float *)mxGetData(arg)) = (float)t; }
    else { *((double *)mxGetData(arg)) = t; }
    mxArray *inputs[] = {ctx, arg};
    const int failed = mexCallMATLAB(1, &result, 2, inputs, "feval");
    const double value = failed || result == NULL ? mxGetNaN() : mxGetScalar(result);
    mxDestroyArray(arg);
    if (result != NULL) { mxDestroyArray(result); }
    return value;
}
static double callback_d(double t, void *ctx) { return callback_value(t, ctx, 0); }
static float callback_f(float t, void *ctx) { return (float)callback_value((double)t, ctx, 1); }
#include "ricemath_cheb_mex_table.h"
#define RM_BAD "ricemath:cheb:bad_argument"
static double elem(const mxArray *a, size_t i)
{
    return mxIsSingle(a) ? (double)((const float *)mxGetData(a))[i]
                         : ((const double *)mxGetData(a))[i];
}
static void set_number(mxArray *out, const char *name, uint64_t value)
{
    mxArray *v = mxCreateNumericMatrix(1, 1, mxUINT64_CLASS, mxREAL);
    *((uint64_t *)mxGetData(v)) = value;
    mxAddField(out, name);
    mxSetField(out, 0, name, v);
}
static mxArray *error_detail(int32_t code, const rm_cheb_error_detail *d)
{
    const char *fields[] = {"status", "kind_name", "code", "set", "position", "field", "reason"};
    mxArray *out = mxCreateStructMatrix(1, 1, 7, fields);
    mxSetField(out, 0, "status", mxCreateDoubleScalar((double)code));
    mxSetField(out, 0, "kind_name", mxCreateString(rm_cheb_error_kind_name(code)));
    mxSetField(out, 0, "code", mxCreateDoubleScalar((double)d->code));
    mxSetField(out, 0, "set", mxCreateDoubleScalar((double)d->set));
    mxSetField(out, 0, "position", mxCreateDoubleScalar((double)(code >> 8) - 1));
    mxSetField(out, 0, "field", mxCreateString(d->field));
    mxSetField(out, 0, "reason", mxCreateString(d->reason));
    if ((d->set & RM_CHEB_DETAIL_EXPECTED) != 0) { set_number(out, "expected", d->expected); }
    if ((d->set & RM_CHEB_DETAIL_FOUND) != 0) { set_number(out, "found", d->found); }
    if ((d->set & RM_CHEB_DETAIL_INDEX) != 0) { set_number(out, "index", d->index); }
    if ((d->set & RM_CHEB_DETAIL_EXPECTED_VALUE) != 0) {
        mxAddField(out, "expected_value");
        mxSetField(out, 0, "expected_value", mxCreateDoubleScalar(d->expected_value));
    }
    if ((d->set & RM_CHEB_DETAIL_FOUND_VALUE) != 0) {
        mxAddField(out, "found_value");
        mxSetField(out, 0, "found_value", mxCreateDoubleScalar(d->found_value));
    }
    return out;
}
static const rm_entry *find_entry(const char *buf)
{
    for (size_t i = 0; i < sizeof rm_table / sizeof rm_table[0]; i++) {
        if (strcmp(buf, rm_table[i].name) == 0) {
            return &rm_table[i];
        }
    }
    mexErrMsgIdAndTxt("ricemath:cheb:unknown_function", "unknown function %s", buf);
    return NULL;
}
static void check_shape(const mxArray *a, char kind, int mode)
{
    const size_t count = mxGetNumberOfElements(a);
    if ((kind == 'V' && mxGetNumberOfDimensions(a) != 2) ||
        (kind == 'V' && count != 0 && mxGetM(a) != 1 && mxGetN(a) != 1)) {
        mexErrMsgIdAndTxt(RM_BAD, "slice arguments must be vectors");
    }
    if (kind == 'N' && (count != 1 || !isfinite(elem(a, 0)) ||
        elem(a, 0) < 0 || elem(a, 0) >= (double)SIZE_MAX ||
        (mode != 1 && elem(a, 0) > 4098) || floor(elem(a, 0)) != elem(a, 0))) {
        mexErrMsgIdAndTxt(RM_BAD, "length or order must be a supported nonnegative integer");
    }
    if (mode != 0 && kind == 'S' && count != 1) {
        mexErrMsgIdAndTxt(RM_BAD, "expected scalar");
    }
}
/* Index of the array argument that sets the output shape, or 0 for a scalar result. */
static size_t shape_arg(const rm_entry *e, const mxArray *prhs[], int *single)
{
    size_t ref = 0;
    for (size_t k = 0; e->sig[k] != '\0'; k++) {
        const mxArray *a = prhs[k + 1];
        if (e->sig[k] == 'F') {
            if (!mxIsClass(a, "function_handle")) { mexErrMsgIdAndTxt(RM_BAD, "expected handle"); }
            continue;
        }
        if ((!mxIsDouble(a) && !mxIsSingle(a)) || mxIsComplex(a) || mxIsSparse(a)) {
            mexErrMsgIdAndTxt(RM_BAD, "arguments must be full real double or single arrays");
        }
        *single = *single || mxIsSingle(a);
        check_shape(a, e->sig[k], e->mode);
        if (e->sig[k] != 'S' || mxGetNumberOfElements(a) == 1) {
            continue;
        }
        if (ref != 0 && mxGetNumberOfElements(prhs[ref]) != mxGetNumberOfElements(a)) {
            mexErrMsgIdAndTxt(RM_BAD, "array arguments must have the same size");
        }
        ref = k + 1;
    }
    return ref;
}
static void store(void *out, size_t i, int single, double value)
{
    if (single) {
        ((float *)out)[i] = (float)value;
    } else {
        ((double *)out)[i] = value;
    }
}
static void keep_handle(rm_args *a, const mxArray *input)
{
    void **slot = a->ctx == NULL ? &a->ctx : &a->ctx2;
    *slot = mxDuplicateArray(input);
}
static void load_args(const rm_entry *e, const mxArray *prhs[], rm_args *a, int single,
                      size_t index)
{
    int slot = 0;
    int vector = 0;
    int integer = 0;
    for (size_t k = 0; e->sig[k] != '\0'; k++) {
        const mxArray *input = prhs[k + 1];
        if (e->sig[k] == 'S') {
            a->x[slot++] = elem(input, mxGetNumberOfElements(input) == 1 ? 0 : index);
        } else if (index != 0) {
            continue;
        } else if (e->sig[k] == 'N') {
            a->z[integer++] = (size_t)elem(input, 0);
        } else if (e->sig[k] == 'F') {
            keep_handle(a, input);
        } else if (e->sig[k] == 'V') {
            a->nv[vector] = mxGetNumberOfElements(input);
            a->v[vector] = mxMalloc(a->nv[vector] * (single ? sizeof(float) : sizeof(double)));
            for (size_t i = 0; i < a->nv[vector]; i++) {
                store(a->v[vector], i, single, elem(input, i));
            }
            vector++;
        } else if (e->sig[k] == 'I') {
            if (mxGetNumberOfElements(input) != 2) {
                mexErrMsgIdAndTxt(RM_BAD, "an interval must have two elements");
            }
            a->iv[0] = elem(input, 0);
            a->iv[1] = elem(input, 1);
        }
    }
}
static mxArray *make_result(const mxArray *ref, int single)
{
    const mxClassID cls = single ? mxSINGLE_CLASS : mxDOUBLE_CLASS;
    if (ref == NULL) {
        return mxCreateNumericMatrix(1, 1, cls, mxREAL);
    }
    return mxCreateNumericArray(mxGetNumberOfDimensions(ref), mxGetDimensions(ref), cls, mxREAL);
}
static size_t output_length(const rm_entry *e, const rm_args *a)
{
    switch (e->mode) {
    case 1: case 10: return a->nv[0];
    case 2: return a->nv[0] + 1;
    case 3: return a->nv[0] > a->nv[1] ? a->nv[0] : a->nv[1];
    case 4: case 5: case 7: case 8: return a->z[0];
    case 9: case 12: return 4;
    case 14: return a->z[1] + 5;
    case 6: return a->nv[0] == 0 ? 0 : a->nv[0] - 1;
    default: return 1;
    }
}
static size_t scratch_length(const rm_entry *e, const rm_args *a)
{
    if (strstr(e->name, "_fast") != NULL) {
        size_t length = 0;
        (void)rm_cheb_fast_work_len(a->nv[0], &length, NULL);
        return length;
    }
    if (e->mode == 14) {
        size_t length = 0;
        rm_cheb_error_detail d = {0};
        return rm_cheb_minimax_work_len(a->z[1], &length, &d) == 0 ? length : 0;
    }
    /* Bound scratch storage before multiplication, including rejected inputs. */
    const size_t order = e->mode == 9 ? a->nv[0] : a->nout;
    const size_t degree = order > 256 ? 256 : order;
    if (e->mode == 9) { return a->nv[0] + degree * degree + 2 * degree; }
    if (e->mode == 6) { return degree * degree + 2 * degree; }
    return 2 * a->nout;
}
static mxArray *make_output(const rm_entry *e, const mxArray *ref, int single, size_t n)
{
    if (e->mode == 0) { return make_result(ref, single); }
    return mxCreateNumericMatrix((mwSize)n, 1, single ? mxSINGLE_CLASS : mxDOUBLE_CLASS,
                                 e->mode == 5 ? mxCOMPLEX : mxREAL);
}
static void *result_at(const mxArray *a, size_t index, size_t width)
{
    void *data = mxGetData(a);
    return index == 0 ? data : (char *)data + index * width;
}
static void finish_entry(const rm_entry *e, rm_args *a, mxArray *plhs[], size_t width,
                         int32_t status, const rm_cheb_error_detail *det)
{
    if (status == 0 && e->mode == 5) { memcpy(mxGetImagData(plhs[0]), a->imag, a->nout * width); }
    if (status == 0 && (e->mode == 6 || e->mode == 8)) { mxSetM(plhs[0], (mwSize)*a->count); }
    if (status == 0 && e->mode == 13) { store(mxGetData(plhs[0]), 0, width == sizeof(float), (double)*a->count); }
    if (status == 0 && (e->mode == 10 || e->mode == 11)) {
        mxArray *both = mxCreateNumericMatrix((mwSize)a->nout, 2, width == sizeof(float) ? mxSINGLE_CLASS : mxDOUBLE_CLASS, mxREAL);
        memcpy(mxGetData(both), mxGetData(plhs[0]), a->nout * width);
        memcpy((char *)mxGetData(both) + a->nout * width, a->imag, a->nout * width);
        mxDestroyArray(plhs[0]);
        plhs[0] = both;
    }
    mxFree(a->v[0]);
    mxFree(a->v[1]);
    mxFree(a->work);
    mxFree(a->imag);
    if (a->ctx != NULL) { mxDestroyArray(a->ctx); }
    if (a->ctx2 != NULL) { mxDestroyArray(a->ctx2); }
    if (status != 0) {
        mxDestroyArray(plhs[0]);
        plhs[0] = mxCreateDoubleMatrix(0, 0, mxREAL);
        mxDestroyArray(plhs[1]);
        plhs[1] = error_detail(status, det);
    }
}
static void run_entry(const rm_entry *e, int nrhs, const mxArray *prhs[], mxArray *plhs[])
{
    const int extra = e->mode == 8 && (size_t)(nrhs - 2) == strlen(e->sig);
    if ((size_t)(nrhs - 1) != strlen(e->sig) && !extra) {
        mexErrMsgIdAndTxt(RM_BAD, "wrong number of arguments for %s", e->name);
    }
    int single = 0;
    const size_t ref = shape_arg(e, prhs, &single);
    const size_t n = e->mode != 0 || ref == 0 ? 1 : mxGetNumberOfElements(prhs[ref]);
    if (n == 0) { plhs[0] = make_result(prhs[ref], single); return; }
    rm_args args = {0};
    load_args(e, prhs, &args, single, 0);
    args.nout = output_length(e, &args);
    args.nw = scratch_length(e, &args);
    if (extra) {
        const mxArray *w = prhs[nrhs - 1];
        if (!mxIsDouble(w) || mxIsComplex(w) || mxIsSparse(w)) {
            mexErrMsgIdAndTxt(RM_BAD, "work length must be real double");
        }
        check_shape(w, 'N', 0);
        args.nw = (size_t)elem(w, 0);
    }
    const size_t width = single ? sizeof(float) : sizeof(double);
    args.work = mxMalloc(args.nw * width);
    args.imag = mxMalloc(args.nout * width);
    size_t count = args.nout;
    args.count = &count;
    plhs[0] = make_output(e, ref == 0 ? NULL : prhs[ref], single, args.nout);
    rm_cheb_error_detail det = {0};
    int32_t st = 0;
    for (size_t i = 0; i < n; i++) {
        if (i != 0) { load_args(e, prhs, &args, single, i); }
        void *out = result_at(plhs[0], i, width);
        st = single ? e->ff(&args, out, &det) : e->fd(&args, out, &det);
        if (st != 0) { break; }
    }
    finish_entry(e, &args, plhs, width, st, &det);
}
static void list_functions(mxArray *plhs[])
{
    const mwSize count = (mwSize)(sizeof rm_table / sizeof rm_table[0]);
    plhs[0] = mxCreateCellMatrix(1, count);
    for (mwIndex i = 0; i < count; i++) {
        mxSetCell(plhs[0], i, mxCreateString(rm_table[i].name));
    }
}
void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[])
{
    char cmd[64];
    if (nrhs < 1) {
        mexErrMsgIdAndTxt(RM_BAD, "a function name is required");
    }
    if (!mxIsChar(prhs[0]) || mxGetString(prhs[0], cmd, sizeof cmd) != 0) {
        mexErrMsgIdAndTxt(RM_BAD, "first argument must be a function name");
    }
    if (nlhs == 2) { plhs[1] = mxCreateDoubleMatrix(0, 0, mxREAL); }
    if (strcmp(cmd, "version") == 0) {
        plhs[0] = mxCreateString(rm_cheb_version());
        return;
    }
    if (strcmp(cmd, "functions") == 0) {
        list_functions(plhs);
        return;
    }
    if (nlhs != 2) {
        mexErrMsgIdAndTxt(RM_BAD, "numeric calls require the call helper");
    }
    run_entry(find_entry(cmd), nrhs, prhs, plhs);
}
