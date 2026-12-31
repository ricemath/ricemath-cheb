/* Copyright (c) 2026 Kevin J. Rice. Included by the harness. */
/* Given the plain API data, when the length UDF runs, then its value matches. */
static int gap_functions(HMODULE module)
{
    LOAD(T_points, length_udf, "xll_minimax_work_len");
    typedef XLOPER12 *(WINAPI *Version)(void);
    LOAD(Version, version_udf, "xll_version");
    if (length_udf == NULL || version_udf == NULL) { return 1; }
    int bad = !equals(version_udf(), rm_cheb_version());
    FILE *file = fopen("tests/data/plain_api.tsv", "r");
    if (file == NULL) { return 1; }
    char line[8192]; SIZE_T rows = 0;
    while (fgets(line, sizeof line, file) != NULL) {
        unsigned degree = 0; unsigned expected = 0;
        if (sscanf(line, "minimax_work_len(%u)\tOk(%u)", &degree, &expected) == 2) {
            const XLOPER12 *got = length_udf((double)degree);
            bad |= got == NULL || got->xltype != xltypeNum || got->val.num != (double)expected;
            ++rows;
        }
    }
    bad |= ferror(file) != 0; (void)fclose(file);
    /* Given boundary degrees, when called, then C values or Excel errors match. */
    const double degrees[] = {0, 1, 49, 50, 51, 256, -1, 0.5, INFINITY, NAN, 1e100};
    for (SIZE_T i = 0; i < sizeof degrees / sizeof degrees[0]; ++i) {
        const double degree = degrees[i];
        size_t expected = 0;
        const int32_t status = degree >= 0 && degree <= 50 && floor(degree) == degree
            ? rm_cheb_minimax_work_len((size_t)degree, &expected, NULL) : RM_CHEB_INVALID_INPUT;
        const XLOPER12 *got = length_udf(degree);
        bad |= status == 0 ? got == NULL || got->xltype != xltypeNum || got->val.num != (double)expected
                           : !is_error_num(got);
    }
    bad |= !equals(version_udf(), rm_cheb_version());
    printf("XLL gap functions: %llu replay rows, %d differences\n", (unsigned long long)rows, bad);
    return rows == 0 || bad;
}
