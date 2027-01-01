/* @generated number forms by tools/gen_c_number_forms.py; plain declarations are manual. */
/*
 * Kinds: 0 ok, 1 invalid_input, 2 too_large, 3 length_mismatch,
 * 4 slice_too_short, 5 empty_slice, 6 no_convergence, 7 null_pointer,
 * 8 panic, 9 unknown_error.
 * A null ptr with len 0 is an empty array. A null ptr with len > 0 gives kind 7.
 * Nonempty arrays must be live and aligned. Writable arrays must not overlap
 * any other array in the call. Scalar output pointers must be aligned and live.
 * A scalar *out, *count, or *len is written only on status 0. Output arrays
 * are not specified after another status. Give each array its length in len.
 * The core length rules appear with each declaration below. MAX_LEN is 4097;
 * MAX_ORDER is 256. Intervals require finite a < b and positive half-width.
 * A callback must not unwind. A value that is not finite gives kind 1 at f.
 * ctx may be null; a null callback gives kind 7. Callbacks may call the library.
 * Each call returns 0 on success, else kind + 256 * (position + 1).
 * Position is the zero-based argument position, including output pointers.
 * If no argument applies, the code is the kind alone. Panic gives 8;
 * an unknown core error gives 9. Decode kind with rm_cheb_error_kind(code),
 * its name with rm_cheb_error_kind_name(code), position with (code >> 8) - 1.
 * The argument names are those in the declarations below. In a function with
 * interval, core names a and b mean interval. In series_add and series_multiply,
 * a and b mean the actual arguments. An unmatched name has no position.
 * The library has no state. Decode a code on any thread, after any other call.
 * detail may be NULL. Otherwise it must be aligned, writable, and disjoint
 * from every other argument (not checked). The library writes the whole struct
 * once at the end of the call, without reading it: all zero on success, else
 * the error details. A null detail does not change the code.
 * field is the core field name, including a or b for interval errors. field
 * and reason are zero-terminated UTF-8; unused text bytes and numbers are zero.
 * set marks the valid number fields. Use one struct per call in progress,
 * including a different struct for a nested call from a callback.
 * Returned strings are static and must not be freed.
 */
#ifndef RICEMATH_CHEB_H
#define RICEMATH_CHEB_H
#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

#define RM_CHEB_OK 0
#define RM_CHEB_INVALID_INPUT 1
#define RM_CHEB_TOO_LARGE 2
#define RM_CHEB_LENGTH_MISMATCH 3
#define RM_CHEB_SLICE_TOO_SHORT 4
#define RM_CHEB_EMPTY_SLICE 5
#define RM_CHEB_NO_CONVERGENCE 6
#define RM_CHEB_NULL_POINTER 7
#define RM_CHEB_PANIC 8
#define RM_CHEB_UNKNOWN_ERROR 9

#define RM_CHEB_DETAIL_EXPECTED 1
#define RM_CHEB_DETAIL_FOUND 2
#define RM_CHEB_DETAIL_INDEX 4
#define RM_CHEB_DETAIL_EXPECTED_VALUE 8
#define RM_CHEB_DETAIL_FOUND_VALUE 16

typedef struct rm_cheb_error_detail { int32_t code; uint32_t set; uint64_t expected; uint64_t found; uint64_t index; double expected_value; double found_value; char field[32]; char reason[128]; } rm_cheb_error_detail;

typedef struct rm_cheb_slice { const double *ptr; size_t len; } rm_cheb_slice;
typedef struct rm_cheb_slice_f32 { const float *ptr; size_t len; } rm_cheb_slice_f32;
typedef struct rm_cheb_slice_mut { double *ptr; size_t len; } rm_cheb_slice_mut;
typedef struct rm_cheb_slice_mut_f32 { float *ptr; size_t len; } rm_cheb_slice_mut_f32;
typedef struct rm_cheb_interval { double a; double b; } rm_cheb_interval;
typedef struct rm_cheb_interval_f32 { float a; float b; } rm_cheb_interval_f32;
typedef struct rm_cheb_minimax_result { double levelled_error; double max_error; size_t iterations; int32_t status; } rm_cheb_minimax_result;
typedef struct rm_cheb_minimax_result_f32 { float levelled_error; float max_error; size_t iterations; int32_t status; } rm_cheb_minimax_result_f32;
typedef double (*rm_cheb_fn)(double t, void *ctx);
typedef float (*rm_cheb_fn_f32)(float t, void *ctx);

/* Points: out.len is the number of points, from 1 to MAX_LEN. */
int32_t rm_cheb_chebyshev_points_first(rm_cheb_slice_mut out, rm_cheb_error_detail *detail);
int32_t rm_cheb_chebyshev_points_first_f32(rm_cheb_slice_mut_f32 out, rm_cheb_error_detail *detail);
/* out.len is the number of second-kind points, from 1 to MAX_LEN. */
int32_t rm_cheb_chebyshev_points_second(rm_cheb_slice_mut out, rm_cheb_error_detail *detail);
int32_t rm_cheb_chebyshev_points_second_f32(rm_cheb_slice_mut_f32 out, rm_cheb_error_detail *detail);
/* Clenshaw: coeffs.len is from 1 to MAX_LEN; out holds one value. */
int32_t rm_cheb_eval_series(rm_cheb_slice coeffs, double x, double *out, rm_cheb_error_detail *detail);
int32_t rm_cheb_eval_series_f32(rm_cheb_slice_f32 coeffs, float x, float *out, rm_cheb_error_detail *detail);
/* coeffs.len is from 1 to MAX_LEN; out holds one value on interval. */
int32_t rm_cheb_eval_series_on(rm_cheb_interval interval, rm_cheb_slice coeffs, double t, double *out, rm_cheb_error_detail *detail);
int32_t rm_cheb_eval_series_on_f32(rm_cheb_interval_f32 interval, rm_cheb_slice_f32 coeffs, float t, float *out, rm_cheb_error_detail *detail);
/* Batch of eval_series: out.len = xs.len. An invalid point gets NaN; bad_index (may be null) gets the first such index. */
int32_t rm_cheb_eval_series_batch(rm_cheb_slice coeffs, rm_cheb_slice xs, rm_cheb_slice_mut out, size_t *bad_index, rm_cheb_error_detail *detail);
/* Batch of eval_series_on: out.len = ts.len. Same rules. */
int32_t rm_cheb_eval_series_on_batch(rm_cheb_interval interval, rm_cheb_slice coeffs, rm_cheb_slice ts, rm_cheb_slice_mut out, size_t *bad_index, rm_cheb_error_detail *detail);
/* Transforms: values.len = coeffs.len, from 1 to MAX_LEN. */
int32_t rm_cheb_values_to_coeffs(rm_cheb_slice values, rm_cheb_slice_mut coeffs, rm_cheb_error_detail *detail);
int32_t rm_cheb_values_to_coeffs_f32(rm_cheb_slice_f32 values, rm_cheb_slice_mut_f32 coeffs, rm_cheb_error_detail *detail);
/* coeffs.len = values.len, from 1 to MAX_LEN. */
int32_t rm_cheb_coeffs_to_values(rm_cheb_slice coeffs, rm_cheb_slice_mut values, rm_cheb_error_detail *detail);
int32_t rm_cheb_coeffs_to_values_f32(rm_cheb_slice_f32 coeffs, rm_cheb_slice_mut_f32 values, rm_cheb_error_detail *detail);
/* values.len = coeffs.len, from 1 to MAX_LEN; first-kind points. */
int32_t rm_cheb_values_first_to_coeffs(rm_cheb_slice values, rm_cheb_slice_mut coeffs, rm_cheb_error_detail *detail);
int32_t rm_cheb_values_first_to_coeffs_f32(rm_cheb_slice_f32 values, rm_cheb_slice_mut_f32 coeffs, rm_cheb_error_detail *detail);
/* coeffs.len = values.len, from 1 to MAX_LEN; first-kind points. */
int32_t rm_cheb_coeffs_to_values_first(rm_cheb_slice coeffs, rm_cheb_slice_mut values, rm_cheb_error_detail *detail);
int32_t rm_cheb_coeffs_to_values_first_f32(rm_cheb_slice_f32 coeffs, rm_cheb_slice_mut_f32 values, rm_cheb_error_detail *detail);
/* Barycentric: out.len is the number of weights, from 1 to MAX_LEN. */
int32_t rm_cheb_barycentric_weights_first(rm_cheb_slice_mut out, rm_cheb_error_detail *detail);
int32_t rm_cheb_barycentric_weights_first_f32(rm_cheb_slice_mut_f32 out, rm_cheb_error_detail *detail);
/* out.len is the number of second-kind weights, from 1 to MAX_LEN. */
int32_t rm_cheb_barycentric_weights_second(rm_cheb_slice_mut out, rm_cheb_error_detail *detail);
int32_t rm_cheb_barycentric_weights_second_f32(rm_cheb_slice_mut_f32 out, rm_cheb_error_detail *detail);
/* values.len is from 1 to MAX_LEN; out holds one interpolated value. */
int32_t rm_cheb_barycentric_eval(rm_cheb_slice values, double x, double *out, rm_cheb_error_detail *detail);
int32_t rm_cheb_barycentric_eval_f32(rm_cheb_slice_f32 values, float x, float *out, rm_cheb_error_detail *detail);
/* values.len is from 1 to MAX_LEN; first-kind interpolation. */
int32_t rm_cheb_barycentric_eval_first(rm_cheb_slice values, double x, double *out, rm_cheb_error_detail *detail);
int32_t rm_cheb_barycentric_eval_first_f32(rm_cheb_slice_f32 values, float x, float *out, rm_cheb_error_detail *detail);
/* Calculus: out.len = coeffs.len = N, from 1 to MAX_LEN. */
int32_t rm_cheb_derivative(rm_cheb_interval interval, rm_cheb_slice coeffs, rm_cheb_slice_mut out, rm_cheb_error_detail *detail);
int32_t rm_cheb_derivative_f32(rm_cheb_interval_f32 interval, rm_cheb_slice_f32 coeffs, rm_cheb_slice_mut_f32 out, rm_cheb_error_detail *detail);
/* out.len = coeffs.len + 1; coeffs.len is from 1 to MAX_LEN. */
int32_t rm_cheb_integral(rm_cheb_interval interval, rm_cheb_slice coeffs, rm_cheb_slice_mut out, rm_cheb_error_detail *detail);
int32_t rm_cheb_integral_f32(rm_cheb_interval_f32 interval, rm_cheb_slice_f32 coeffs, rm_cheb_slice_mut_f32 out, rm_cheb_error_detail *detail);
/* coeffs.len is from 1 to MAX_LEN; out holds one definite integral. */
int32_t rm_cheb_definite_integral(rm_cheb_interval interval, rm_cheb_slice coeffs, double *out, rm_cheb_error_detail *detail);
int32_t rm_cheb_definite_integral_f32(rm_cheb_interval_f32 interval, rm_cheb_slice_f32 coeffs, float *out, rm_cheb_error_detail *detail);
/* Algebra: out.len = max(a.len, b.len); inputs have 1 to MAX_LEN values. */
int32_t rm_cheb_series_add(rm_cheb_slice a, rm_cheb_slice b, rm_cheb_slice_mut out, rm_cheb_error_detail *detail);
int32_t rm_cheb_series_add_f32(rm_cheb_slice_f32 a, rm_cheb_slice_f32 b, rm_cheb_slice_mut_f32 out, rm_cheb_error_detail *detail);
/* a.len, b.len, and out.len are each from 1 to MAX_LEN; product is truncated. */
int32_t rm_cheb_series_multiply(rm_cheb_slice a, rm_cheb_slice b, rm_cheb_slice_mut out, rm_cheb_error_detail *detail);
int32_t rm_cheb_series_multiply_f32(rm_cheb_slice_f32 a, rm_cheb_slice_f32 b, rm_cheb_slice_mut_f32 out, rm_cheb_error_detail *detail);
/* Eigenvalues: h.len = n*n, re.len = im.len = n, 1 <= n <= MAX_ORDER; h changes. */
int32_t rm_cheb_hessenberg_eigenvalues(rm_cheb_slice_mut h, size_t n, rm_cheb_slice_mut re, rm_cheb_slice_mut im, rm_cheb_error_detail *detail);
int32_t rm_cheb_hessenberg_eigenvalues_f32(rm_cheb_slice_mut_f32 h, size_t n, rm_cheb_slice_mut_f32 re, rm_cheb_slice_mut_f32 im, rm_cheb_error_detail *detail);
/* Roots: coeffs.len >= 1, trimmed degree d <= MAX_ORDER; out.len >= d,
 * work.len >= d*d + 2*d. Only out[0..*count] holds roots on success. */
int32_t rm_cheb_values_to_coeffs_fast(rm_cheb_slice values, rm_cheb_slice_mut coeffs, rm_cheb_slice_mut work, rm_cheb_error_detail *detail);
int32_t rm_cheb_values_to_coeffs_fast_f32(rm_cheb_slice_f32 values, rm_cheb_slice_mut_f32 coeffs, rm_cheb_slice_mut_f32 work, rm_cheb_error_detail *detail);
int32_t rm_cheb_values_first_to_coeffs_fast(rm_cheb_slice values, rm_cheb_slice_mut coeffs, rm_cheb_slice_mut work, rm_cheb_error_detail *detail);
int32_t rm_cheb_values_first_to_coeffs_fast_f32(rm_cheb_slice_f32 values, rm_cheb_slice_mut_f32 coeffs, rm_cheb_slice_mut_f32 work, rm_cheb_error_detail *detail);
int32_t rm_cheb_coeffs_to_values_fast(rm_cheb_slice coeffs, rm_cheb_slice_mut values, rm_cheb_slice_mut work, rm_cheb_error_detail *detail);
int32_t rm_cheb_coeffs_to_values_fast_f32(rm_cheb_slice_f32 coeffs, rm_cheb_slice_mut_f32 values, rm_cheb_slice_mut_f32 work, rm_cheb_error_detail *detail);
int32_t rm_cheb_coeffs_to_values_first_fast(rm_cheb_slice coeffs, rm_cheb_slice_mut values, rm_cheb_slice_mut work, rm_cheb_error_detail *detail);
int32_t rm_cheb_coeffs_to_values_first_fast_f32(rm_cheb_slice_f32 coeffs, rm_cheb_slice_mut_f32 values, rm_cheb_slice_mut_f32 work, rm_cheb_error_detail *detail);
int32_t rm_cheb_values_to_coeffs_u(rm_cheb_slice values, rm_cheb_slice std_dev, rm_cheb_slice_mut coeffs, rm_cheb_slice_mut coeffs_std, rm_cheb_error_detail *detail);
int32_t rm_cheb_values_to_coeffs_u_f32(rm_cheb_slice_f32 values, rm_cheb_slice_f32 std_dev, rm_cheb_slice_mut_f32 coeffs, rm_cheb_slice_mut_f32 coeffs_std, rm_cheb_error_detail *detail);
int32_t rm_cheb_coeffs_to_values_u(rm_cheb_slice coeffs, rm_cheb_slice std_dev, rm_cheb_slice_mut values, rm_cheb_slice_mut values_std, rm_cheb_error_detail *detail);
int32_t rm_cheb_coeffs_to_values_u_f32(rm_cheb_slice_f32 coeffs, rm_cheb_slice_f32 std_dev, rm_cheb_slice_mut_f32 values, rm_cheb_slice_mut_f32 values_std, rm_cheb_error_detail *detail);
int32_t rm_cheb_eval_series_u(rm_cheb_slice coeffs, rm_cheb_slice std_dev, double x, double *out, double *out_std, rm_cheb_error_detail *detail);
int32_t rm_cheb_eval_series_u_f32(rm_cheb_slice_f32 coeffs, rm_cheb_slice_f32 std_dev, float x, float *out, float *out_std, rm_cheb_error_detail *detail);
int32_t rm_cheb_amplitude_phase(double re, double re_std, double im, double im_std, rm_cheb_slice_mut out, rm_cheb_error_detail *detail);
int32_t rm_cheb_amplitude_phase_f32(float re, float re_std, float im, float im_std, rm_cheb_slice_mut_f32 out, rm_cheb_error_detail *detail);
int32_t rm_cheb_fast_work_len(size_t n, size_t *out, rm_cheb_error_detail *detail);
int32_t rm_cheb_fast_work_len_f32(size_t n, size_t *out, rm_cheb_error_detail *detail);
int32_t rm_cheb_roots(rm_cheb_interval interval, rm_cheb_slice coeffs, rm_cheb_slice_mut out, rm_cheb_slice_mut work, size_t *count, rm_cheb_error_detail *detail);
int32_t rm_cheb_roots_f32(rm_cheb_interval_f32 interval, rm_cheb_slice_f32 coeffs, rm_cheb_slice_mut_f32 out, rm_cheb_slice_mut_f32 work, size_t *count, rm_cheb_error_detail *detail);
/* values.len is from 1 to MAX_LEN; out holds the derivative in unit coordinates. */
int32_t rm_cheb_barycentric_derivative(rm_cheb_slice values, double x, double *out, rm_cheb_error_detail *detail);
int32_t rm_cheb_barycentric_derivative_f32(rm_cheb_slice_f32 values, float x, float *out, rm_cheb_error_detail *detail);
/* values.len is from 1 to MAX_LEN; out holds the derivative in unit coordinates. */
int32_t rm_cheb_barycentric_derivative_first(rm_cheb_slice values, double x, double *out, rm_cheb_error_detail *detail);
int32_t rm_cheb_barycentric_derivative_first_f32(rm_cheb_slice_f32 values, float x, float *out, rm_cheb_error_detail *detail);
/* out.len = 4: min location, min value, max location, max value.
 * For trimmed degree d, work.len >= coeffs.len + d*d + 2*d. */
int32_t rm_cheb_series_extrema(rm_cheb_interval interval, rm_cheb_slice coeffs, rm_cheb_slice_mut out, rm_cheb_slice_mut work, rm_cheb_error_detail *detail);
int32_t rm_cheb_series_extrema_f32(rm_cheb_interval_f32 interval, rm_cheb_slice_f32 coeffs, rm_cheb_slice_mut_f32 out, rm_cheb_slice_mut_f32 work, rm_cheb_error_detail *detail);
/* Input and coeffs lengths are from 1 to MAX_LEN; work.len >= 2*coeffs.len.
 * b must be nonzero at each sample. */
int32_t rm_cheb_series_quotient(rm_cheb_slice a, rm_cheb_slice b, rm_cheb_slice_mut coeffs, rm_cheb_slice_mut work, rm_cheb_error_detail *detail);
int32_t rm_cheb_series_quotient_f32(rm_cheb_slice_f32 a, rm_cheb_slice_f32 b, rm_cheb_slice_mut_f32 coeffs, rm_cheb_slice_mut_f32 work, rm_cheb_error_detail *detail);
/* Input and coeffs lengths are from 1 to MAX_LEN; work.len >= 2*coeffs.len.
 * g must map each sample into [-1, 1]; core fields a/b mean f/g. */
int32_t rm_cheb_series_compose(rm_cheb_slice f, rm_cheb_slice g, rm_cheb_slice_mut coeffs, rm_cheb_slice_mut work, rm_cheb_error_detail *detail);
int32_t rm_cheb_series_compose_f32(rm_cheb_slice_f32 f, rm_cheb_slice_f32 g, rm_cheb_slice_mut_f32 coeffs, rm_cheb_slice_mut_f32 work, rm_cheb_error_detail *detail);
/* Added series routines. Same error codes and argument order as the routines above. */
/* out.len = coeffs.len + 1; coeffs.len is from 1 to MAX_LEN; out holds x times the series. */
int32_t rm_cheb_series_multiply_x(rm_cheb_slice coeffs, rm_cheb_slice_mut out, rm_cheb_error_detail *detail);
int32_t rm_cheb_series_multiply_x_f32(rm_cheb_slice_f32 coeffs, rm_cheb_slice_mut_f32 out, rm_cheb_error_detail *detail);
/* a.len = out.len, from 1 to MAX_LEN; a holds monomial coefficients, out Chebyshev coefficients. */
int32_t rm_cheb_series_from_monomial(rm_cheb_slice a, rm_cheb_slice_mut out, rm_cheb_error_detail *detail);
int32_t rm_cheb_series_from_monomial_f32(rm_cheb_slice_f32 a, rm_cheb_slice_mut_f32 out, rm_cheb_error_detail *detail);
/* coeffs.len = out.len, from 1 to MAX_LEN; work.len >= 2 * coeffs.len. */
int32_t rm_cheb_series_to_monomial(rm_cheb_slice coeffs, rm_cheb_slice_mut out, rm_cheb_slice_mut work, rm_cheb_error_detail *detail);
int32_t rm_cheb_series_to_monomial_f32(rm_cheb_slice_f32 coeffs, rm_cheb_slice_mut_f32 out, rm_cheb_slice_mut_f32 work, rm_cheb_error_detail *detail);
/* coeffs.len is from 1 to MAX_LEN; out holds one derivative value at t. */
int32_t rm_cheb_derivative_at(rm_cheb_interval interval, rm_cheb_slice coeffs, double t, double *out, rm_cheb_error_detail *detail);
int32_t rm_cheb_derivative_at_f32(rm_cheb_interval_f32 interval, rm_cheb_slice_f32 coeffs, float t, float *out, rm_cheb_error_detail *detail);
/* out.len = coeffs.len; out holds the m-th derivative series. */
int32_t rm_cheb_derivative_n(rm_cheb_interval interval, rm_cheb_slice coeffs, size_t m, rm_cheb_slice_mut out, rm_cheb_error_detail *detail);
int32_t rm_cheb_derivative_n_f32(rm_cheb_interval_f32 interval, rm_cheb_slice_f32 coeffs, size_t m, rm_cheb_slice_mut_f32 out, rm_cheb_error_detail *detail);
/* coeffs.len is from 1 to MAX_LEN; out holds the integral from u to v. */
int32_t rm_cheb_integral_between(rm_cheb_interval interval, rm_cheb_slice coeffs, double u, double v, double *out, rm_cheb_error_detail *detail);
int32_t rm_cheb_integral_between_f32(rm_cheb_interval_f32 interval, rm_cheb_slice_f32 coeffs, float u, float v, float *out, rm_cheb_error_detail *detail);
/* out.len weights, from 1 to MAX_LEN. */
int32_t rm_cheb_clenshaw_curtis_weights(rm_cheb_slice_mut out, rm_cheb_error_detail *detail);
int32_t rm_cheb_clenshaw_curtis_weights_f32(rm_cheb_slice_mut_f32 out, rm_cheb_error_detail *detail);
/* out.len weights, from 1 to MAX_LEN. */
int32_t rm_cheb_fejer_weights(rm_cheb_slice_mut out, rm_cheb_error_detail *detail);
int32_t rm_cheb_fejer_weights_f32(rm_cheb_slice_mut_f32 out, rm_cheb_error_detail *detail);
/* Construction: 1 <= coeffs.len <= MAX_LEN; work.len >= coeffs.len. */
int32_t rm_cheb_from_fn(rm_cheb_fn f, void *ctx, rm_cheb_interval interval, rm_cheb_slice_mut coeffs, rm_cheb_slice_mut work, rm_cheb_error_detail *detail);
int32_t rm_cheb_from_fn_f32(rm_cheb_fn_f32 f, void *ctx, rm_cheb_interval_f32 interval, rm_cheb_slice_mut_f32 coeffs, rm_cheb_slice_mut_f32 work, rm_cheb_error_detail *detail);
/* Adaptive construction: coeffs.len >= 33; work.len holds the largest size
 * 17, 33, 65, ... <= min(coeffs.len, MAX_LEN). *len is the chopped length. */
int32_t rm_cheb_from_fn_adaptive(rm_cheb_fn f, void *ctx, rm_cheb_interval interval, double tol, rm_cheb_slice_mut coeffs, rm_cheb_slice_mut work, size_t *len, rm_cheb_error_detail *detail);
int32_t rm_cheb_from_fn_adaptive_f32(rm_cheb_fn_f32 f, void *ctx, rm_cheb_interval_f32 interval, float tol, rm_cheb_slice_mut_f32 coeffs, rm_cheb_slice_mut_f32 work, size_t *len, rm_cheb_error_detail *detail);
/* Best polynomial (Remez). degree <= 50; *len is the work length for the degree. */
int32_t rm_cheb_minimax_work_len(size_t degree, size_t *len, rm_cheb_error_detail *detail);
/* coeffs.len = degree + 1; work.len >= rm_cheb_minimax_work_len(degree). status in result: 0 converged, 1 rounding limit. */
int32_t rm_cheb_minimax(rm_cheb_fn f, void *ctx, rm_cheb_interval interval, double tol, size_t max_iter, rm_cheb_slice_mut coeffs, rm_cheb_slice_mut work, rm_cheb_minimax_result *result, rm_cheb_error_detail *detail);
int32_t rm_cheb_minimax_f32(rm_cheb_fn_f32 f, void *ctx, rm_cheb_interval_f32 interval, float tol, size_t max_iter, rm_cheb_slice_mut_f32 coeffs, rm_cheb_slice_mut_f32 work, rm_cheb_minimax_result_f32 *result, rm_cheb_error_detail *detail);
/* Weighted form: w(t) must be finite and greater than 0. */
int32_t rm_cheb_minimax_weighted(rm_cheb_fn f, void *fctx, rm_cheb_fn w, void *wctx, rm_cheb_interval interval, double tol, size_t max_iter, rm_cheb_slice_mut coeffs, rm_cheb_slice_mut work, rm_cheb_minimax_result *result, rm_cheb_error_detail *detail);
int32_t rm_cheb_minimax_weighted_f32(rm_cheb_fn_f32 f, void *fctx, rm_cheb_fn_f32 w, void *wctx, rm_cheb_interval_f32 interval, float tol, size_t max_iter, rm_cheb_slice_mut_f32 coeffs, rm_cheb_slice_mut_f32 work, rm_cheb_minimax_result_f32 *result, rm_cheb_error_detail *detail);


/* @generated number forms: begin */
typedef struct rm_ratio { int64_t num; int64_t den; } rm_ratio;
typedef struct rm_cheb_slice_ratio { const rm_ratio *ptr; size_t len; } rm_cheb_slice_ratio;
typedef struct rm_cheb_slice_i64 { const int64_t *ptr; size_t len; } rm_cheb_slice_i64;
typedef struct rm_cheb_interval_ratio { rm_ratio a; rm_ratio b; } rm_cheb_interval_ratio;
typedef struct rm_cheb_interval_i64 { int64_t a; int64_t b; } rm_cheb_interval_i64;
int32_t rm_cheb_barycentric_eval_ratio(rm_cheb_slice_ratio values, rm_ratio x, double* out, rm_cheb_slice_mut work, rm_cheb_error_detail *detail);
int32_t rm_cheb_barycentric_eval_i64(rm_cheb_slice_i64 values, int64_t x, double* out, rm_cheb_slice_mut work, rm_cheb_error_detail *detail);
int32_t rm_cheb_barycentric_eval_first_ratio(rm_cheb_slice_ratio values, rm_ratio x, double* out, rm_cheb_slice_mut work, rm_cheb_error_detail *detail);
int32_t rm_cheb_barycentric_eval_first_i64(rm_cheb_slice_i64 values, int64_t x, double* out, rm_cheb_slice_mut work, rm_cheb_error_detail *detail);
int32_t rm_cheb_barycentric_derivative_ratio(rm_cheb_slice_ratio values, rm_ratio x, double* out, rm_cheb_slice_mut work, rm_cheb_error_detail *detail);
int32_t rm_cheb_barycentric_derivative_i64(rm_cheb_slice_i64 values, int64_t x, double* out, rm_cheb_slice_mut work, rm_cheb_error_detail *detail);
int32_t rm_cheb_barycentric_derivative_first_ratio(rm_cheb_slice_ratio values, rm_ratio x, double* out, rm_cheb_slice_mut work, rm_cheb_error_detail *detail);
int32_t rm_cheb_barycentric_derivative_first_i64(rm_cheb_slice_i64 values, int64_t x, double* out, rm_cheb_slice_mut work, rm_cheb_error_detail *detail);
int32_t rm_cheb_definite_integral_ratio(rm_cheb_interval_ratio interval, rm_cheb_slice_ratio coeffs, double* out, rm_cheb_slice_mut work, rm_cheb_error_detail *detail);
int32_t rm_cheb_definite_integral_i64(rm_cheb_interval_i64 interval, rm_cheb_slice_i64 coeffs, double* out, rm_cheb_slice_mut work, rm_cheb_error_detail *detail);
int32_t rm_cheb_derivative_at_ratio(rm_cheb_interval_ratio interval, rm_cheb_slice_ratio coeffs, rm_ratio t, double* out, rm_cheb_slice_mut work, rm_cheb_error_detail *detail);
int32_t rm_cheb_derivative_at_i64(rm_cheb_interval_i64 interval, rm_cheb_slice_i64 coeffs, int64_t t, double* out, rm_cheb_slice_mut work, rm_cheb_error_detail *detail);
int32_t rm_cheb_integral_between_ratio(rm_cheb_interval_ratio interval, rm_cheb_slice_ratio coeffs, rm_ratio u, rm_ratio v, double* out, rm_cheb_slice_mut work, rm_cheb_error_detail *detail);
int32_t rm_cheb_integral_between_i64(rm_cheb_interval_i64 interval, rm_cheb_slice_i64 coeffs, int64_t u, int64_t v, double* out, rm_cheb_slice_mut work, rm_cheb_error_detail *detail);
int32_t rm_cheb_eval_series_ratio(rm_cheb_slice_ratio coeffs, rm_ratio x, double* out, rm_cheb_slice_mut work, rm_cheb_error_detail *detail);
int32_t rm_cheb_eval_series_i64(rm_cheb_slice_i64 coeffs, int64_t x, double* out, rm_cheb_slice_mut work, rm_cheb_error_detail *detail);
int32_t rm_cheb_eval_series_on_ratio(rm_cheb_interval_ratio interval, rm_cheb_slice_ratio coeffs, rm_ratio t, double* out, rm_cheb_slice_mut work, rm_cheb_error_detail *detail);
int32_t rm_cheb_eval_series_on_i64(rm_cheb_interval_i64 interval, rm_cheb_slice_i64 coeffs, int64_t t, double* out, rm_cheb_slice_mut work, rm_cheb_error_detail *detail);
int32_t rm_cheb_amplitude_phase_ratio(rm_ratio re, rm_ratio re_std, rm_ratio im, rm_ratio im_std, rm_cheb_slice_mut out, rm_cheb_error_detail *detail);
int32_t rm_cheb_amplitude_phase_i64(int64_t re, int64_t re_std, int64_t im, int64_t im_std, rm_cheb_slice_mut out, rm_cheb_error_detail *detail);
/* @generated number forms: end */

int32_t rm_cheb_error_kind(int32_t code);
const char *rm_cheb_error_kind_name(int32_t code);
const char *rm_cheb_status_name(int32_t status);
const char *rm_cheb_version(void);

#ifdef __cplusplus
}
#endif
#endif
