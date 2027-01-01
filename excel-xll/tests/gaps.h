/* Copyright (c) 2026 Kevin J. Rice. Included by the harness. */
/* Given the plain API data, when the length UDF runs, then its value matches. */
static int gap_length_replay(T_points length_udf)
{
    FILE *file = fopen("tests/data/plain_api.tsv", "r");
    if (file == NULL) { return 1; }
    int bad = 0; char line[8192]; SIZE_T rows = 0;
    while (fgets(line, sizeof line, file) != NULL) {
        if (strncmp(line, "minimax_work_len(", 17) != 0) { continue; }
        char *end = NULL;
        const double degree = strtod(line + 17, &end);
        if (end == line + 17 || strncmp(end, ")\tOk(", 5) != 0) { bad = 1; continue; }
        const char *start = end + 5;
        const double expected = strtod(start, &end);
        if (end == start || strcmp(end, ")\n") != 0) { bad = 1; continue; }
        const XLOPER12 *got = length_udf(degree);
        bad |= got == NULL || got->xltype != xltypeNum || got->val.num != expected;
        ++rows;
    }
    bad |= ferror(file) != 0; (void)fclose(file);
    printf("XLL scratch length replay: %llu rows, %d differences\n", (unsigned long long)rows, bad);
    return rows == 0 || bad;
}
/* Given the plain API data, when the length UDF runs, then its value matches. */
static int gap_functions(HMODULE module)
{
    LOAD(T_points, length_udf, "xll_minimax_work_len");
    typedef XLOPER12 *(WINAPI *Version)(void);
    LOAD(Version, version_udf, "xll_version");
    if (length_udf == NULL || version_udf == NULL) { return 1; }
    int bad = !equals(version_udf(), rm_cheb_version());
    bad |= gap_length_replay(length_udf);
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
    printf("XLL gap functions: boundary degrees and version, %d differences\n", bad);
    return bad;
}
