"""Unit tests for tools/check_c_exports.py: the header reader and the comparison.

Run with: python3 -I tools/test_check_c_exports.py
"""

import importlib
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
check = importlib.import_module("check_c_exports")


class DeclaredNamesTest(unittest.TestCase):
    """The header reader finds only file-level rm_ function declarations."""

    def test_name_in_comment_is_not_a_declaration(self) -> None:
        """A name inside a block or line comment is skipped."""
        text = (
            "/* int32_t rm_cheb_old(double x); */\n"
            "// rm_cheb_older(void)\n"
            "int32_t rm_cheb_new(void);\n"
        )
        assert check.declared_names(text) == {"rm_cheb_new"}

    def test_callback_parameter_is_not_a_declaration(self) -> None:
        """A callback type used as a parameter does not add its own name."""
        text = "int32_t rm_cheb_apply(rm_cheb_fn f, void *ctx, double *out);\n"
        assert check.declared_names(text) == {"rm_cheb_apply"}

    def test_function_pointer_parameter_is_not_a_declaration(self) -> None:
        """A parameter declared as a function pointer with an rm_ name is not a declaration."""
        text = "int32_t rm_cheb_apply2(double (*rm_cheb_cb)(double t), double *out);\n"
        assert check.declared_names(text) == {"rm_cheb_apply2"}

    def test_declaration_on_three_lines_is_one_name(self) -> None:
        """A declaration split over three lines gives one name."""
        text = "int32_t\nrm_cheb_split(\n    double x,\n    double *out);\n"
        assert check.declared_names(text) == {"rm_cheb_split"}

    def test_macro_is_not_a_declaration(self) -> None:
        """Macros, with or without arguments and continuation lines, are skipped."""
        text = (
            "#define RM_CHEB_OK 0\n"
            "#define RM_CHEB_MULTI(x) (x)\n"
            "#define RM_CHEB_LONG(a) \\\n"
            "    rm_cheb_hidden(a)\n"
        )
        assert check.declared_names(text) == set()

    def test_static_inline_function_is_not_a_declaration(self) -> None:
        """A static inline function with a body is not an exported declaration."""
        text = "static inline int32_t rm_cheb_local(double x) { return 0; }\n"
        assert check.declared_names(text) == set()

    def test_typedef_function_pointer_is_not_a_declaration(self) -> None:
        """A typedef of a function pointer is skipped."""
        text = "typedef double (*rm_cheb_fn)(double t, void *ctx);\n"
        assert check.declared_names(text) == set()

    def test_struct_field_function_pointer_is_not_a_declaration(self) -> None:
        """A function pointer field inside a struct body is skipped."""
        text = (
            "typedef struct rm_cheb_holder { double (*rm_cheb_field)(double); int n; }"
            " rm_cheb_holder;\n"
        )
        assert check.declared_names(text) == set()

    def test_extern_c_block_is_read_at_file_level(self) -> None:
        """Declarations inside an extern "C" block are read."""
        text = 'extern "C" {\nint32_t rm_cheb_wrapped(void);\n}\n'
        assert check.declared_names(text) == {"rm_cheb_wrapped"}

    def test_name_without_rm_prefix_is_ignored(self) -> None:
        """A function whose name lacks the rm_ prefix is not checked."""
        text = "int32_t other_cheb_name(void);\n"
        assert check.declared_names(text) == set()


class CompareTest(unittest.TestCase):
    """The comparison reports a name that is in one list only."""

    def test_equal_lists_have_no_problem(self) -> None:
        """Equal sets give no problem line."""
        assert check.compare({"rm_a", "rm_b"}, {"rm_a", "rm_b"}) == []

    def test_removed_declaration_is_reported(self) -> None:
        """A name exported but missing from the header is reported."""
        problems = check.compare({"rm_a", "rm_b"}, {"rm_a"})
        assert problems == ["exported, not in the header: rm_b"]

    def test_extra_declaration_is_reported(self) -> None:
        """A name in the header but not exported is reported."""
        problems = check.compare({"rm_a"}, {"rm_a", "rm_c"})
        assert problems == ["in the header, not exported: rm_c"]


if __name__ == "__main__":
    unittest.main()
