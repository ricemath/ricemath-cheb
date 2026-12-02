#include "ricemath_cheb.h"
#include <math.h>
#include <stdio.h>

static double exponential(double t, void *ctx)
{
    (void)ctx;
    return exp(t);
}

int main(void)
{
    rm_cheb_interval interval = {0, 1};
    rm_cheb_interval unit = {-1, 1};
    double coeffs[65] = {0};
    double work[65] = {0};
    double value = 0;
    double polynomial[3] = {-0.5, 0, 1};
    double roots[2] = {0};
    float points[5] = {0};
    rm_cheb_error_detail detail;
    size_t len = 0;
    size_t count = 0;
    int32_t status = rm_cheb_from_fn_adaptive(exponential, NULL, interval,
        1e-14, (rm_cheb_slice_mut){coeffs, 65},
        (rm_cheb_slice_mut){work, 65}, &len, NULL);
    printf("adaptive: %d %zu\n", (int)status, len);
    if (status != RM_CHEB_OK) {
        return 1;
    }
    if (rm_cheb_eval_series_on(interval, (rm_cheb_slice){coeffs, len},
        0.5, &value, NULL) != RM_CHEB_OK) {
        return 1;
    }
    printf("value: %.17g\n", value);
    if (rm_cheb_definite_integral(interval, (rm_cheb_slice){coeffs, len},
        &value, NULL) != RM_CHEB_OK) {
        return 1;
    }
    printf("integral: %.17g\n", value);
    if (rm_cheb_roots(unit, (rm_cheb_slice){polynomial, 3},
        (rm_cheb_slice_mut){roots, 2}, (rm_cheb_slice_mut){work, 65},
        &count, NULL) != RM_CHEB_OK) {
        return 1;
    }
    printf("roots: %zu", count);
    for (size_t i = 0; i < count; ++i) {
        printf(" %.17g", roots[i]);
    }
    printf("\n");
    if (rm_cheb_chebyshev_points_second_f32(
        (rm_cheb_slice_mut_f32){points, 5}, NULL) != RM_CHEB_OK) {
        return 1;
    }
    printf("points:");
    for (size_t i = 0; i < 5; ++i) {
        printf(" %.9g", (double)points[i]);
    }
    printf("\n");
    status = rm_cheb_eval_series((rm_cheb_slice){NULL, 0}, 0, &value, &detail);
    printf("error: %d %s %d (kind %d)\n", (int)status,
        rm_cheb_error_kind_name(status), (int)((status >> 8) - 1),
        (int)rm_cheb_error_kind(status));
    printf("field: %s\n", detail.field);
    return 0;
}
