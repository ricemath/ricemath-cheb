"""Exercise catalogue failures and the binding-specific example adapter without pytest."""

import copy
import importlib
import json
import unittest

from check_assistant import (
    DATA,
    QUESTIONS,
    ROOT,
    build,
    check,
    public,
    run,
    same,
    search,
    self_test,
)


class AssistantTests(unittest.TestCase):
    """Check valid data, missing entries, damaged results and search failures."""

    @classmethod
    def setUpClass(cls) -> None:
        """Load the catalogue and the current Python backend once."""
        cls.data = json.loads((ROOT / DATA).read_text(encoding="utf-8"))
        cls.questions = [
            line.split("\t")
            for line in (ROOT / QUESTIONS).read_text(encoding="utf-8").splitlines()
            if line
        ]
        cls.functions = public(importlib.import_module("pyrmathcheb"))

    def test_all_functions_examples_and_questions(self) -> None:
        """Every public base has an entry, a true example and searchable text."""
        self.assertEqual(check(self.data, self.questions, self.functions), [])
        self.assertEqual(self_test(self.data, self.questions, self.functions), [])

    def test_each_missing_entry_is_named(self) -> None:
        """Removing any function entry fails and identifies that function."""
        for entry in self.data["functions"]:
            with self.subTest(function=entry["function"]):
                data = copy.deepcopy(self.data)
                data["functions"].remove(entry)
                self.assertIn(
                    f"{entry['function']}: no entry",
                    check(data, self.questions, self.functions),
                )

    def test_wrong_result_is_rejected(self) -> None:
        """A stored result with the wrong shape cannot pass an example check."""
        data = copy.deepcopy(self.data)
        for entry in data["functions"]:
            entry["example"]["result"] = "incorrect result"
        errors = check(data, self.questions, self.functions)
        for entry in data["functions"]:
            self.assertTrue(
                any(e.startswith(f"{entry['function']}: the example") for e in errors)
            )

    def test_in_place_outputs_and_callback_are_checked(self) -> None:
        """Output lists and safe callable examples are meaningful and repeatable."""
        original = copy.deepcopy(self.data)
        by_name = {e["function"]: e for e in self.data["functions"]}
        for name in ("chebyshev_points_second", "from_fn", "minimax_weighted"):
            entry = by_name[name]
            self.assertTrue(
                same(run(self.functions[name], entry), entry["example"]["result"])
            )
        self.assertEqual(
            by_name["chebyshev_points_second"]["example"]["result"]["out"], [-1, 0, 1]
        )
        coeffs = by_name["from_fn"]["example"]["result"]["coeffs"]
        self.assertTrue(same(coeffs, [0.5, 0.0, 0.5]))
        self.assertEqual(self.data, original)
        polynomial = build(None, {"polynomial": [1, 2, 3]})
        self.assertEqual(polynomial(2), 17)

    def test_each_question_is_in_first_three(self) -> None:
        """Every original plain-language question finds the required function."""
        for question, name in self.questions:
            with self.subTest(question=question):
                self.assertIn(name, search(self.data["functions"], question)[:3])
                self.assertNotIn(name, question)

    def test_broken_question_and_sort_order_fail(self) -> None:
        """Unmatched questions, duplicates and unsorted data each produce a fault."""
        first = self.data["functions"][0]["function"]
        self.assertTrue(
            any(
                "question 'zzz'" in error
                for error in check(self.data, [["zzz", first]], self.functions)
            )
        )
        data = copy.deepcopy(self.data)
        data["functions"].reverse()
        self.assertTrue(
            any("not sorted" in e for e in check(data, self.questions, self.functions))
        )
        data = copy.deepcopy(self.data)
        data["functions"].insert(0, data["functions"][0])
        self.assertTrue(
            any("twice" in e for e in check(data, self.questions, self.functions))
        )

    def test_forms_belong_to_base_entries(self) -> None:
        """Every exported precision or uncertainty form belongs to its base entry."""
        package = importlib.import_module("pyrmathcheb")
        forms = {form for entry in self.data["functions"] for form in entry["forms"]}
        exported = {
            name for name in package.__all__ if callable(getattr(package, name))
        }
        self.assertEqual(
            forms,
            exported
            - self.functions.keys()
            - {name for name in exported if isinstance(getattr(package, name), type)},
        )


if __name__ == "__main__":
    unittest.main()
