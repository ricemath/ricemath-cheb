/* MEX gateway of the ricemath.cheb functions over the C library. */
#include <stdio.h>
#include <string.h>
#include "mex.h"
#include "ricemath_cheb.h"
typedef struct {
    double iv[2];
    void *v;
    size_t nv;
    double x[2];
} rm_args;
typedef struct {
    const char *name;
    const char *sig;
    int32_t (*fd)(const rm_args *, void *, rm_cheb_error_detail *);
    int32_t (*ff)(const rm_args *, void *, rm_cheb_error_detail *);
} rm_entry;
#include "ricemath_cheb_mex_table.h"
#define RM_BAD "ricemath:cheb:bad_argument"
static double elem(const mxArray *a, size_t i)
{
    if (mxIsSingle(a)) {
        return (double)((const float *)mxGetData(a))[i];
    }
    return ((const double *)mxGetData(a))[i];
}
static void check_arg(const mxArray *a)
{
    if ((!mxIsDouble(a) && !mxIsSingle(a)) || mxIsComplex(a)) {
        mexErrMsgIdAndTxt(RM_BAD, "arguments must be real double or single arrays");
    }
}
static void raise_status(int32_t code, const rm_cheb_error_detail *det)
{
    char id[96];
    char msg[256];
    (void)snprintf(id, sizeof id, "ricemath:cheb:%s", rm_cheb_error_kind_name(code));
    (void)snprintf(msg, sizeof msg, "%s (argument %d, field %s): %s",
                   rm_cheb_error_kind_name(code), (int)(code >> 8), det->field, det->reason);
    mexErrMsgIdAndTxt(id, "%s", msg);
}
static const rm_entry *find_entry(const mxArray *name)
{
    char buf[64];
    if (!mxIsChar(name) || mxGetString(name, buf, sizeof buf) != 0) {
        mexErrMsgIdAndTxt(RM_BAD, "first argument must be a function name");
    }
    for (size_t i = 0; i < sizeof rm_table / sizeof rm_table[0]; i++) {
        if (strcmp(buf, rm_table[i].name) == 0) {
            return &rm_table[i];
        }
    }
    mexErrMsgIdAndTxt("ricemath:cheb:unknown_function", "unknown function %s", buf);
    return NULL;
}
/* Index of the array argument that sets the output shape, or 0 for a scalar result. */
static size_t shape_arg(const rm_entry *e, const mxArray *prhs[])
{
    size_t ref = 0;
    for (size_t k = 0; e->sig[k] != '\0'; k++) {
        const mxArray *a = prhs[k + 1];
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
static int any_single(int nrhs, const mxArray *prhs[])
{
    int single = 0;
    for (int k = 1; k < nrhs; k++) {
        check_arg(prhs[k]);
        single = single || mxIsSingle(prhs[k]);
    }
    return single;
}
static void load_fixed(const rm_entry *e, const mxArray *prhs[], rm_args *a,
                       int single)
{
    for (size_t k = 0; e->sig[k] != '\0'; k++) {
        const mxArray *input = prhs[k + 1];
        if (e->sig[k] == 'V') {
            a->nv = mxGetNumberOfElements(input);
            a->v = mxMalloc(a->nv * (single ? sizeof(float) : sizeof(double)));
            for (size_t i = 0; i < a->nv; i++) {
                if (single) {
                    ((float *)a->v)[i] = (float)elem(input, i);
                } else {
                    ((double *)a->v)[i] = elem(input, i);
                }
            }
        } else if (e->sig[k] == 'I') {
            if (mxGetNumberOfElements(input) != 2) {
                mexErrMsgIdAndTxt(RM_BAD, "an interval must have two elements");
            }
            a->iv[0] = elem(input, 0);
            a->iv[1] = elem(input, 1);
        }
    }
}
static void load_scalars(const rm_entry *e, const mxArray *prhs[], size_t i, rm_args *args)
{
    int slot = 0;
    for (size_t k = 0; e->sig[k] != '\0'; k++) {
        if (e->sig[k] == 'S') {
            const mxArray *a = prhs[k + 1];
            args->x[slot] = elem(a, mxGetNumberOfElements(a) == 1 ? 0 : i);
            slot++;
        }
    }
}
static mxArray *make_result(const mxArray *ref, size_t n, int single)
{
    const mwSize one[2] = {1, 1};
    const mxClassID cls = single ? mxSINGLE_CLASS : mxDOUBLE_CLASS;
    if (n == 1 || ref == NULL) {
        return mxCreateNumericArray(2, one, cls, mxREAL);
    }
    return mxCreateNumericArray(mxGetNumberOfDimensions(ref), mxGetDimensions(ref), cls, mxREAL);
}
static void run_entry(const rm_entry *e, int nrhs, const mxArray *prhs[], mxArray *plhs[])
{
    if ((size_t)(nrhs - 1) != strlen(e->sig)) {
        mexErrMsgIdAndTxt(RM_BAD, "wrong number of arguments for %s", e->name);
    }
    const int single = any_single(nrhs, prhs);
    const size_t ref = shape_arg(e, prhs);
    const size_t n = ref == 0 ? 1 : mxGetNumberOfElements(prhs[ref]);
    plhs[0] = make_result(ref == 0 ? NULL : prhs[ref], n, single);
    rm_args args = {{0.0, 0.0}, NULL, 0, {0.0, 0.0}};
    load_fixed(e, prhs, &args, single);
    for (size_t i = 0; i < n; i++) {
        rm_cheb_error_detail det;
        load_scalars(e, prhs, i, &args);
        void *out = (char *)mxGetData(plhs[0]) + i * (single ? sizeof(float) : sizeof(double));
        const int32_t st = single ? e->ff(&args, out, &det) : e->fd(&args, out, &det);
        if (st != 0) {
            raise_status(st, &det);
        }
    }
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
    char cmd[16];
    if (nrhs < 1) {
        mexErrMsgIdAndTxt(RM_BAD, "a function name is required");
    }
    if (nlhs > 1) {
        mexErrMsgIdAndTxt(RM_BAD, "at most one output");
    }
    if (mxIsChar(prhs[0]) && mxGetString(prhs[0], cmd, sizeof cmd) == 0) {
        if (strcmp(cmd, "version") == 0) {
            plhs[0] = mxCreateString(rm_cheb_version());
            return;
        }
        if (strcmp(cmd, "functions") == 0) {
            list_functions(plhs);
            return;
        }
    }
    run_entry(find_entry(prhs[0]), nrhs, prhs, plhs);
}
