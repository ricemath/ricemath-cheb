"""Unit tests for tools/check_c_exports.py (header reader and comparison)."""

import os
import sys
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import check_c_exports as check  # noqa: E402


class DeclaredNamesTest(unittest.TestCase):
    def test_name_in_comment_is_not_a_declaration(self):
        text = "/* int32_t rm_cheb_old(double x); */\n// rm_cheb_older(void)\nint32_t rm_cheb_new(void);\n"
        self.assertEqual(check.declared_names(text), {"rm_cheb_new"})

    def test_callback_parameter_is_not_a_declaration(self):
        text = "int32_t rm_cheb_apply(rm_cheb_fn f, void *ctx, double *out);\n"
        self.assertEqual(check.declared_names(text), {"rm_cheb_apply"})

    def test_function_pointer_parameter_is_not_a_declaration(self):
        text = "int32_t rm_cheb_apply2(double (*rm_cheb_cb)(double t), double *out);\n"
        self.assertEqual(check.declared_names(text), {"rm_cheb_apply2"})

    def test_declaration_on_three_lines_is_one_name(self):
        text = "int32_t\nrm_cheb_split(\n    double x,\n    double *out);\n"
        self.assertEqual(check.declared_names(text), {"rm_cheb_split"})

    def test_macro_is_not_a_declaration(self):
        text = "#define RM_CHEB_OK 0\n#define RM_CHEB_MULTI(x) (x)\n#define RM_CHEB_LONG(a) \\\n    rm_cheb_hidden(a)\n"
        self.assertEqual(check.declared_names(text), set())

    def test_static_inline_function_is_not_a_declaration(self):
        text = "static inline int32_t rm_cheb_local(double x) { return 0; }\n"
        self.assertEqual(check.declared_names(text), set())

    def test_typedef_function_pointer_is_not_a_declaration(self):
        text = "typedef double (*rm_cheb_fn)(double t, void *ctx);\n"
        self.assertEqual(check.declared_names(text), set())

    def test_struct_field_function_pointer_is_not_a_declaration(self):
        text = "typedef struct rm_cheb_holder { double (*rm_cheb_field)(double); int n; } rm_cheb_holder;\n"
        self.assertEqual(check.declared_names(text), set())

    def test_extern_c_block_is_read_at_file_level(self):
        text = 'extern "C" {\nint32_t rm_cheb_wrapped(void);\n}\n'
        self.assertEqual(check.declared_names(text), {"rm_cheb_wrapped"})

    def test_name_without_rm_prefix_is_ignored(self):
        text = "int32_t other_cheb_name(void);\n"
        self.assertEqual(check.declared_names(text), set())


class CompareTest(unittest.TestCase):
    def test_equal_lists_have_no_problem(self):
        self.assertEqual(check.compare({"rm_a", "rm_b"}, {"rm_a", "rm_b"}), [])

    def test_removed_declaration_is_reported(self):
        problems = check.compare({"rm_a", "rm_b"}, {"rm_a"})
        self.assertEqual(problems, ["exported, not in the header: rm_b"])

    def test_extra_declaration_is_reported(self):
        problems = check.compare({"rm_a"}, {"rm_a", "rm_c"})
        self.assertEqual(problems, ["in the header, not exported: rm_c"])


if __name__ == "__main__":
    unittest.main()
