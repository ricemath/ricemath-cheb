/* Copyright (c) 2026 Kevin J. Rice. Native test of deferred number-form names. */
#include <stdio.h>
#include <string.h>
static const char *const procedures[] = {
#define UDF(name, id, shape, help) #name,
#include "udf_list.h"
#undef UDF
};
#include "number_forms.h"

int main(void)
{
    int failures = 0;
    /* Given a plain UDF, when its ratio or integer form is read, then defer it. */
    for (size_t i = 0; i < sizeof procedures / sizeof procedures[0]; ++i) {
        char name[160];
        (void)snprintf(name, sizeof name, "%s_ratio", procedures[i]);
        failures += !deferred_number_form(name);
        (void)snprintf(name, sizeof name, "%s_i64", procedures[i]);
        failures += !deferred_number_form(name);
        failures += deferred_number_form(procedures[i]);
    }
    /* Given an unknown name or ending, when coverage runs, then keep the fault. */
    static const char *const unknown[] = {
        "unknown_ratio", "unknown_i64", "eval_series_ratio_extra", "eval_series_i64_extra",
        "eval_series_ratio_i64", "eval_series_i64_ratio", "eval_series_f32", "eval_seriesratio",
        "eval_seriesi64", "eval_series_onward_ratio", "_ratio", "_i64", ""
    };
    for (size_t i = 0; i < sizeof unknown / sizeof unknown[0]; ++i) {
        failures += deferred_number_form(unknown[i]);
    }
    printf("XLL number-form coverage: %zu plain UDFs and %zu unknown names; failures=%d\n",
           sizeof procedures / sizeof procedures[0], sizeof unknown / sizeof unknown[0], failures);
    return failures == 0 ? 0 : 1;
}
