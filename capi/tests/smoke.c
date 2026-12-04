#include "ricemath_cheb.h"
#include <math.h>
#include <stdio.h>
#include <string.h>

static unsigned checks;
static int failed;
static void check(int condition, const char *label, const char *expression)
{
    ++checks;
    if (!condition) {
        printf("FAIL: %s: %s\n", label, expression);
        failed = 1;
    }
}

#define CHECK(test) check((test), label, #test)
#define JOIN_(a, b) a##b
#define JOIN(a, b) JOIN_(a, b)
#define API(name, suffix) JOIN(rm_cheb_##name, suffix)
#define IN(a, n) ((Slice){(a), (n)})
#define OUT(a, n) ((Mut){(a), (n)})

/* Given valid and invalid inputs, exercise every numeric export in both types. */
#define NUMERIC_TESTS(T, S, TOL) \
static T JOIN(line, S)(T t, void *ctx) { (void)ctx; return t; } \
static T JOIN(square, S)(T t, void *ctx) { (void)ctx; return t * t; } \
static T JOIN(bad, S)(T t, void *ctx) { (void)t; (void)ctx; return NAN; } \
static void JOIN(finite_array, S)(const T *values, size_t len, const char *label) \
{ \
    for (size_t j = 0; j < len; ++j) { \
        CHECK(isfinite(values[j])); \
    } \
} \
static void JOIN(points_and_evaluation, S)(void) \
{ \
    const char *label = "numeric" #S; \
    typedef API(slice, S) Slice; \
    typedef API(slice_mut, S) Mut; \
    typedef API(interval, S) Interval; \
    Interval on = {0, 2}; \
    T p[5] = {0}; \
    T c[3] = {1, 2, 3}; \
    T y = 99; \
    CHECK(API(chebyshev_points_first, S)(OUT(p, 5), NULL) == RM_CHEB_OK); \
    JOIN(finite_array, S)(p, 5, label); \
    CHECK(API(chebyshev_points_second, S)(OUT(p, 3), NULL) == RM_CHEB_OK); \
    CHECK(p[0] == -1 && p[1] == 0 && p[2] == 1); \
    CHECK(API(eval_series, S)(IN(c, 3), 1, &y, NULL) == RM_CHEB_OK); \
    CHECK(y == 6); \
    CHECK(API(eval_series_on, S)(on, IN(c, 3), 1.5, &y, NULL) == RM_CHEB_OK); \
    CHECK(isfinite(y)); \
} \
static void JOIN(transforms, S)(void) \
{ \
    const char *label = "numeric" #S; \
    typedef API(slice, S) Slice; \
    typedef API(slice_mut, S) Mut; \
    T a[4] = {0}; \
    T values[4] = {1, 2, 4, 3}; \
    CHECK(API(values_to_coeffs, S)(IN(values, 4), OUT(a, 4), NULL) == RM_CHEB_OK); \
    JOIN(finite_array, S)(a, 4, label); \
    CHECK(API(coeffs_to_values, S)(IN(values, 4), OUT(a, 4), NULL) == RM_CHEB_OK); \
    JOIN(finite_array, S)(a, 4, label); \
    CHECK(API(values_first_to_coeffs, S)(IN(values, 4), OUT(a, 4), NULL) == RM_CHEB_OK); \
    JOIN(finite_array, S)(a, 4, label); \
    CHECK(API(coeffs_to_values_first, S)(IN(values, 4), OUT(a, 4), NULL) == RM_CHEB_OK); \
    JOIN(finite_array, S)(a, 4, label); \
} \
static void JOIN(barycentric, S)(void) \
{ \
    const char *label = "numeric" #S; \
    typedef API(slice, S) Slice; \
    typedef API(slice_mut, S) Mut; \
    T p[5] = {0}; \
    T samples[3] = {2, 5, 7}; \
    T y = 99; \
    CHECK(API(barycentric_weights_first, S)(OUT(p, 5), NULL) == RM_CHEB_OK); \
    JOIN(finite_array, S)(p, 5, label); \
    CHECK(API(barycentric_weights_second, S)(OUT(p, 5), NULL) == RM_CHEB_OK); \
    JOIN(finite_array, S)(p, 5, label); \
    CHECK(API(barycentric_eval, S)(IN(samples, 3), 0.25, &y, NULL) == RM_CHEB_OK); \
    CHECK(isfinite(y)); \
    CHECK(API(barycentric_derivative, S)(IN(samples, 3), 0.25, &y, NULL) == RM_CHEB_OK); \
    CHECK(isfinite(y)); \
    CHECK(API(barycentric_derivative_first, S)(IN(samples, 3), 0.25, &y, NULL) == RM_CHEB_OK); \
    CHECK(isfinite(y)); \
    CHECK(API(barycentric_eval_first, S)(IN(samples, 3), 0.25, &y, NULL) == RM_CHEB_OK); \
    CHECK(isfinite(y)); \
} \
static void JOIN(calculus_and_algebra, S)(void) \
{ \
    const char *label = "numeric" #S; \
    typedef API(slice, S) Slice; \
    typedef API(slice_mut, S) Mut; \
    typedef API(interval, S) Interval; \
    Interval wide = {0, 4}; \
    T a[4] = {0}; \
    T calc[3] = {1, 4, 0.5}; \
    T linear[2] = {1, 4}; \
    T lhs[2] = {1, 2}; \
    T rhs[1] = {3}; \
    T factor[2] = {3, 0.5}; \
    T work[4] = {0}; \
    T zero[1] = {0}; \
    T y = 99; \
    CHECK(API(derivative, S)(wide, IN(linear, 2), OUT(a, 2), NULL) == RM_CHEB_OK); \
    CHECK(a[0] == 2 && a[1] == 0); \
    CHECK(API(integral, S)(wide, IN(calc, 3), OUT(a, 4), NULL) == RM_CHEB_OK); \
    JOIN(finite_array, S)(a, 4, label); \
    CHECK(API(definite_integral, S)(wide, IN(calc, 3), &y, NULL) == RM_CHEB_OK); \
    CHECK(isfinite(y)); \
    CHECK(API(series_add, S)(IN(lhs, 2), IN(rhs, 1), OUT(a, 2), NULL) == RM_CHEB_OK); \
    CHECK(a[0] == 4 && a[1] == 2); \
    CHECK(API(series_multiply, S)(IN(lhs, 2), IN(factor, 2), OUT(a, 3), NULL) == RM_CHEB_OK); \
    JOIN(finite_array, S)(a, 3, label); \
    CHECK(API(series_multiply_x, S)(IN(linear, 2), OUT(a, 3), NULL) == RM_CHEB_OK); \
    CHECK(a[0] == 2 && a[1] == 1 && a[2] == 2); \
    CHECK(API(series_from_monomial, S)(IN(linear, 2), OUT(a, 2), NULL) == RM_CHEB_OK); \
    CHECK(a[0] == 1 && a[1] == 4); \
    CHECK(API(series_to_monomial, S)(IN(linear, 2), OUT(a, 2), OUT(work, 4), NULL) == RM_CHEB_OK); \
    CHECK(a[0] == 1 && a[1] == 4); \
    CHECK(API(derivative_at, S)(wide, IN(linear, 2), 1, &y, NULL) == RM_CHEB_OK); \
    CHECK(y == 2); \
    CHECK(API(derivative_n, S)(wide, IN(linear, 2), 1, OUT(a, 2), NULL) == RM_CHEB_OK); \
    CHECK(a[0] == 2 && a[1] == 0); \
    CHECK(API(integral_between, S)(wide, IN(linear, 2), 0, 4, &y, NULL) == RM_CHEB_OK); \
    CHECK(y == 4); \
    CHECK(API(clenshaw_curtis_weights, S)(OUT(a, 1), NULL) == RM_CHEB_OK); \
    CHECK(a[0] == 2); \
    CHECK(API(fejer_weights, S)(OUT(a, 1), NULL) == RM_CHEB_OK); \
    CHECK(a[0] == 2); \
<<<<<<< HEAD
    CHECK(API(barycentric_derivative, S)(IN(rhs, 1), 0, &y, NULL) == RM_CHEB_OK); \
    CHECK(y == 0); \
    CHECK(API(barycentric_derivative, S)(IN(NULL, 0), 0, &y, NULL) == 261); \
    CHECK(API(barycentric_derivative_first, S)(IN(rhs, 1), 0, &y, NULL) == RM_CHEB_OK); \
    CHECK(y == 0); \
    CHECK(API(barycentric_derivative_first, S)(IN(NULL, 0), 0, &y, NULL) == 261); \
    CHECK(API(series_extrema, S)(wide, IN(rhs, 1), OUT(a, 4), OUT(work, 4), NULL) == RM_CHEB_OK); \
    CHECK(a[0] == wide.a && a[1] == 3 && a[2] == wide.a && a[3] == 3); \
    CHECK(API(series_extrema, S)(wide, IN(rhs, 1), OUT(a, 4), OUT(NULL, 0), NULL) == 1028); \
    CHECK(API(series_quotient, S)(IN(rhs, 1), IN(rhs, 1), OUT(a, 1), OUT(work, 4), NULL) == RM_CHEB_OK); \
    CHECK(a[0] == 1); \
    CHECK(API(series_quotient, S)(IN(rhs, 1), IN(zero, 1), OUT(a, 1), OUT(work, 4), NULL) == 513); \
    CHECK(API(series_compose, S)(IN(rhs, 1), IN(zero, 1), OUT(a, 1), OUT(work, 4), NULL) == RM_CHEB_OK); \
    CHECK(a[0] == 3); \
    CHECK(API(series_compose, S)(IN(rhs, 1), IN(rhs, 1), OUT(a, 1), OUT(work, 4), NULL) == 513); \
=======
    CHECK(API(series_quotient, S)(IN(lhs, 2), IN(rhs, 1), OUT(a, 2), OUT(work, 4), NULL) == RM_CHEB_OK); \
    CHECK(fabs((double)a[0] - 1.0 / 3.0) < 1e-6 && fabs((double)a[1] - 2.0 / 3.0) < 1e-6); \
    CHECK(API(series_compose, S)(IN(lhs, 2), IN(rhs, 0), OUT(a, 2), OUT(work, 4), NULL) == 517); \
    CHECK(API(series_compose, S)(IN(NULL, 1), IN(rhs, 1), OUT(a, 2), OUT(work, 4), NULL) == 263); \
    CHECK(API(series_compose, S)(IN(lhs, 2), IN(rhs, 1), OUT(a, 2), OUT(work, 4), NULL) == 513); \
    rhs[0] = 0; \
    CHECK(API(series_compose, S)(IN(lhs, 2), IN(rhs, 1), OUT(a, 2), OUT(work, 4), NULL) == RM_CHEB_OK); \
    CHECK(a[0] == 1 && a[1] == 0); \
>>>>>>> origin/dev-001
} \
static void JOIN(eigenvalues_and_roots, S)(void) \
{ \
    const char *label = "numeric" #S; \
    typedef API(slice, S) Slice; \
    typedef API(slice_mut, S) Mut; \
    typedef API(interval, S) Interval; \
    Interval unit = {-1, 1}; \
    T h[4] = {0, -1, 1, 0}; \
    T re[2] = {0}; \
    T im[2] = {0}; \
    T root_c[2] = {0.25, 1}; \
    T roots[4] = {0}; \
    T work[33] = {0}; \
    size_t count = 99; \
    CHECK(API(hessenberg_eigenvalues, S)(OUT(h, 4), 2, OUT(re, 2), OUT(im, 2), NULL) == RM_CHEB_OK); \
    CHECK(re[0] == 0 && re[1] == 0 && im[0] == -1 && im[1] == 1); \
    JOIN(finite_array, S)(h, 4, label); \
    CHECK(API(roots, S)(unit, IN(root_c, 2), OUT(roots, 2), OUT(work, 8), &count, NULL) == RM_CHEB_OK); \
    CHECK(count == 1 && fabs((double)roots[0] + 0.25) < (TOL)); \
    CHECK(API(series_extrema, S)(unit, IN(root_c, 2), OUT(work, 33), OUT(roots, 4), NULL) == RM_CHEB_OK); \
    CHECK(roots[0] == -1 && roots[1] == (T)-0.75 && roots[2] == 1 && roots[3] == (T)1.25); \
} \
static void JOIN(construction, S)(void) \
{ \
    const char *label = "numeric" #S; \
    typedef API(slice_mut, S) Mut; \
    typedef API(interval, S) Interval; \
    Interval unit = {-1, 1}; \
    Interval on = {0, 2}; \
    T coeffs[33] = {0}; \
    T work[33] = {0}; \
    size_t len = 99; \
    CHECK(API(from_fn, S)(JOIN(line, S), NULL, on, OUT(coeffs, 2), OUT(work, 2), NULL) == RM_CHEB_OK); \
    CHECK(coeffs[0] == 1 && coeffs[1] == 1); \
    CHECK(API(from_fn_adaptive, S)(JOIN(square, S), NULL, unit, (T)(TOL), OUT(coeffs, 33), OUT(work, 33), &len, NULL) == RM_CHEB_OK); \
    CHECK(len == 3); \
    JOIN(finite_array, S)(coeffs, 33, label); \
} \
static void JOIN(numeric, S)(void) \
{ \
    JOIN(points_and_evaluation, S)(); \
    JOIN(transforms, S)(); \
    JOIN(barycentric, S)(); \
    JOIN(calculus_and_algebra, S)(); \
    JOIN(eigenvalues_and_roots, S)(); \
    JOIN(construction, S)(); \
} \
static void JOIN(numeric_errors, S)(void) \
{ \
    const char *label = "numeric errors" #S; \
    typedef API(slice, S) Slice; \
    typedef API(slice_mut, S) Mut; \
    typedef API(interval, S) Interval; \
    Interval on = {0, 2}; \
    Interval invalid = {2, 1}; \
    T c[3] = {1, 2, 3}; \
    T coeffs[2] = {0}; \
    T work[2] = {0}; \
    T large[4098] = {0}; \
    T values[4] = {1, 2, 3, 4}; \
    T y = 99; \
    CHECK(API(eval_series, S)(IN(NULL, 0), 0, &y, NULL) == 261); \
    CHECK(y == 99); \
    CHECK(API(eval_series, S)(IN(NULL, 3), 0, &y, NULL) == 263); \
    CHECK(y == 99); \
    CHECK(API(eval_series_on, S)(invalid, IN(c, 3), 0, &y, NULL) == 257); \
    CHECK(y == 99); \
    CHECK(API(eval_series, S)(IN(c, 3), 0, NULL, NULL) == 775); \
    CHECK(API(from_fn, S)(JOIN(bad, S), NULL, on, OUT(coeffs, 2), OUT(work, 2), NULL) == 257); \
    CHECK(API(from_fn, S)(NULL, NULL, on, OUT(coeffs, 2), OUT(work, 2), NULL) == 263); \
    CHECK(API(values_to_coeffs, S)(IN(values, 4), OUT(c, 3), NULL) == 515); \
    CHECK(API(chebyshev_points_first, S)(OUT(large, 4098), NULL) == 258); \
    CHECK(API(roots, S)(on, IN(c, 3), OUT(coeffs, 2), OUT(work, 2), NULL, NULL) == 1287); \
    CHECK(API(eval_series, S)(IN(c, 3), 1, &y, NULL) == RM_CHEB_OK); \
}
NUMERIC_TESTS(double, , 1e-15)
NUMERIC_TESTS(float, _f32, 1e-6)

/* Given poisoned details, errors replace them and success clears every byte. */
static void error_details(void)
{
    const char *label = "error details";
    rm_cheb_error_detail detail;
    double values[4] = {1, 2, 3, 4};
    double coeffs[3] = {0};
    double value = 99;
    const rm_cheb_interval invalid = {2, 1};
    memset(&detail, 0xA5, sizeof(detail));
    CHECK(rm_cheb_eval_series_on(invalid, (rm_cheb_slice){values, 4}, 0, &value, &detail) == 257);
    CHECK(detail.code == 257 && detail.set == 0);
    CHECK(strcmp(detail.field, "b") == 0);
    CHECK(strcmp(detail.reason, "must be greater than a") == 0);
    CHECK(rm_cheb_values_to_coeffs((rm_cheb_slice){values, 4}, (rm_cheb_slice_mut){coeffs, 3}, &detail) == 515);
    CHECK(detail.code == 515 && detail.expected == 4 && detail.found == 3);
    CHECK(detail.set == (RM_CHEB_DETAIL_EXPECTED | RM_CHEB_DETAIL_FOUND));
    CHECK(rm_cheb_eval_series((rm_cheb_slice){values, 4}, 0, &value, &detail) == 0);
    for (size_t i = 0; i < sizeof(detail); ++i) {
        CHECK(((const unsigned char *)&detail)[i] == 0);
    }
}

int main(void)
{
    const char *label = "layout and metadata";
    CHECK(sizeof(rm_cheb_interval) == 2 * sizeof(double));
    CHECK(sizeof(rm_cheb_interval_f32) == 2 * sizeof(float));
    CHECK(offsetof(rm_cheb_slice, len) == sizeof(void *));
    CHECK(sizeof(rm_cheb_error_detail) == 208);
    CHECK(offsetof(rm_cheb_error_detail, code) == 0);
    CHECK(offsetof(rm_cheb_error_detail, set) == 4);
    CHECK(offsetof(rm_cheb_error_detail, expected) == 8);
    CHECK(offsetof(rm_cheb_error_detail, found) == 16);
    CHECK(offsetof(rm_cheb_error_detail, index) == 24);
    CHECK(offsetof(rm_cheb_error_detail, expected_value) == 32);
    CHECK(offsetof(rm_cheb_error_detail, found_value) == 40);
    CHECK(offsetof(rm_cheb_error_detail, field) == 48);
    CHECK(offsetof(rm_cheb_error_detail, reason) == 80);
    /* Stop before ABI calls if a layout check fails. */
    if (!failed) {
        const char *names[] = {"ok", "invalid_input", "too_large", "length_mismatch",
            "slice_too_short", "empty_slice", "no_convergence", "null_pointer",
            "panic", "unknown_error"};
        error_details();
        numeric();
        numeric_f32();
        numeric_errors();
        numeric_errors_f32();
        for (int32_t i = 0; i < 10; ++i) {
            CHECK(strcmp(rm_cheb_status_name(i), names[i]) == 0);
            CHECK(strcmp(rm_cheb_error_kind_name(i), names[i]) == 0);
            CHECK(strcmp(rm_cheb_error_kind_name(i + 256), names[i]) == 0);
        }
        CHECK(strcmp(rm_cheb_status_name(99), "unknown") == 0);
        CHECK(rm_cheb_error_kind(513) == 1);
        CHECK(strcmp(rm_cheb_error_kind_name(99), "unknown") == 0);
        CHECK(rm_cheb_version()[0] != '\0');
    }
    printf("%u checks\n", checks);
    return failed;
}
