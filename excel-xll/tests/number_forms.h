/* Copyright (c) 2026 Kevin J. Rice. Included after the UDF procedure names. */
#ifndef RICEMATH_XLL_TEST_NUMBER_FORMS_H
#define RICEMATH_XLL_TEST_NUMBER_FORMS_H

/* The forms of this language come with its own task. Keep unknown names visible. */
static int deferred_number_form(const char *name)
{
    const char *suffix = strrchr(name, '_');
    if (suffix == NULL || (strcmp(suffix, "_ratio") != 0 && strcmp(suffix, "_i64") != 0)) { return 0; }
    size_t plain_len = (size_t)(suffix - name);
    for (size_t i = 0; i < sizeof procedures / sizeof procedures[0]; ++i) {
        if (strlen(procedures[i]) == plain_len && strncmp(name, procedures[i], plain_len) == 0) { return 1; }
    }
    return 0;
}
#endif
