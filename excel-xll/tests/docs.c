/* Copyright (c) 2026 Kevin J. Rice. Included by the harness. */
/* Given the guide, when the exported UDFs run, then its example and table match. */
static int docs_example_line(char *line, SIZE_T capacity, const char *label, const XLOPER12 *value)
{
    int used = snprintf(line, capacity, "%s =", label);
    if (used < 0 || (SIZE_T)used >= capacity || value == NULL) { return 1; }
    if (value->xltype == xltypeErr) {
        if (value->val.err != xlerrNum) { return 1; }
        int added = snprintf(line + used, capacity - (SIZE_T)used, " #NUM!");
        return added < 0 || (SIZE_T)added >= capacity - (SIZE_T)used;
    }
    const XLOPER12 *items = value;
    SIZE_T count = 1;
    if (value->xltype == xltypeMulti) {
        if (value->val.array.rows != 1 || value->val.array.columns <= 0 || value->val.array.lparray == NULL) { return 1; }
        count = (SIZE_T)value->val.array.columns; items = value->val.array.lparray;
    }
    for (SIZE_T i = 0; i < count; ++i) {
        if (items[i].xltype != xltypeNum) { return 1; }
        int added = snprintf(line + used, capacity - (SIZE_T)used, " %.12g", items[i].val.num);
        if (added < 0 || (SIZE_T)added >= capacity - (SIZE_T)used) { return 1; }
        used += added;
    }
    return 0;
}
static int docs_examples(HMODULE module, char lines[4][256])
{
    LOAD(T_eval, evaluate, "xll_eval_series");
    LOAD(T_total, integrate, "xll_definite_integral");
    LOAD(Unary, convert, "xll_series_from_monomial");
    LOAD(T_points, points, "xll_chebyshev_points_first");
    if (evaluate == NULL || integrate == NULL || convert == NULL || points == NULL) { return 1; }
    const double coeffs[] = {1.5, 2, 0.5};
    const double powers[] = {1, 2, 3};
    XLOPER12 storage[3]; XLOPER12 p = array(coeffs, 3, storage);
    int bad = docs_example_line(lines[0], 256, "CHEB.EVAL_SERIES({1.5,2,0.5},0.5)", evaluate(&p, 0.5));
    bad |= docs_example_line(lines[1], 256, "CHEB.DEFINITE_INTEGRAL(0,2,{1.5,2,0.5})", integrate(0, 2, &p));
    p = array(powers, 3, storage);
    bad |= docs_example_line(lines[2], 256, "CHEB.SERIES_FROM_MONOMIAL({1,2,3},3)", convert(&p, 3));
    bad |= docs_example_line(lines[3], 256, "CHEB.CHEBYSHEV_POINTS_FIRST(0)", points(0));
    return bad;
}
static int docs_read_line(FILE *file, char *line, int capacity)
{
    if (fgets(line, capacity, file) == NULL) { return 0; }
    line[strcspn(line, "\r\n")] = '\0';
    return 1;
}
static int docs_compare(FILE *file, const char *const expected[4])
{
    char line[1024];
    if (!docs_read_line(file, line, sizeof line) || strcmp(line, "```text") != 0) {
        fprintf(stderr, "XLL docs: expected text block after example marker\n"); return 1;
    }
    for (SIZE_T i = 0; i < 4; ++i) {
        if (!docs_read_line(file, line, sizeof line)) { line[0] = '\0'; }
        if (strcmp(line, expected[i]) != 0) {
            fprintf(stderr, "XLL docs: example line %llu differs\n  document: %s\n  XLL:      %s\n",
                    (unsigned long long)(i + 1), line, expected[i]); return 1;
        }
    }
    if (!docs_read_line(file, line, sizeof line) || strcmp(line, "```") != 0) {
        fprintf(stderr, "XLL docs: extra example line or missing closing fence: %s\n", line); return 1;
    }
    return 0;
}
static int docs_check(HMODULE module)
{
    char expected[4][256] = {{0}};
    if (docs_examples(module, expected)) { fprintf(stderr, "XLL docs: example call failed\n"); return 1; }
    for (SIZE_T i = 0; i < 4; ++i) { puts(expected[i]); }
    FILE *file = fopen("docs/excel-xll.md", "r");
    if (file == NULL) { fprintf(stderr, "XLL docs: missing docs/excel-xll.md\n"); return 1; }
    const char *const lines[] = {expected[0], expected[1], expected[2], expected[3]};
    int seen[sizeof ids / sizeof ids[0]] = {0};
    int markers = 0; int bad = 0; char line[1024];
    while (docs_read_line(file, line, sizeof line)) {
        for (SIZE_T i = 0; i < sizeof ids / sizeof ids[0]; ++i) {
            char cell[128]; (void)snprintf(cell, sizeof cell, "| `%s` |", ids[i]);
            if (strncmp(line, cell, strlen(cell)) == 0) { ++seen[i]; }
        }
        if (strcmp(line, "<!-- expected output of the XLL harness example -->") == 0) {
            ++markers; bad |= docs_compare(file, lines);
        }
    }
    if (ferror(file)) { bad = 1; }
    (void)fclose(file);
    for (SIZE_T i = 0; i < sizeof ids / sizeof ids[0]; ++i) {
        if (seen[i] != 1) { fprintf(stderr, "XLL docs: expected one function table row for %s; found %d\n", ids[i], seen[i]); bad = 1; }
    }
    if (markers != 1) { fprintf(stderr, "XLL docs: expected one example marker; found %d\n", markers); bad = 1; }
    return bad;
}
