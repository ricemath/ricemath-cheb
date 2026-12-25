"""Each failure of tools/bibliography.py --check, proved on a small sample repository."""

import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

TOOL = Path(__file__).resolve().parents[2] / "tools" / "bibliography.py"

SRC = "pub fn alpha() {}\npub fn beta() {}\n"
WORKS = '[w1]\nkind = "paper"\nauthors = ["A, B."]\ntitle = "T"\nyear = 2000\nchecked = "no"\n'
FUNCS = (
    '["alpha"]\nkind = "definition"\nmethod = "docs/methods/adaptive.md#alpha"\n\n'
    '["beta"]\nkind = "published"\nmethod = "docs/methods/adaptive.md#beta"\n'
    'refs = [{ work = "w1", locator = "p. 1", read = "direct", role = "formula" }]\n'
)
METHODS = "# M\n\n## alpha\n\ntext\n\n## beta\n\ntext\n"


def make(root: Path, **over: str) -> None:
    """Write a sample repository; `over` replaces a file by its key."""
    files = {
        "src/adaptive.rs": SRC,
        "docs/bibliography/works.toml": WORKS,
        "docs/bibliography/functions.toml": FUNCS,
        "docs/bibliography/first-gaps.txt": "",
        "docs/missing-citations.txt": "",
        "docs/methods/adaptive.md": METHODS,
        "README.md": "# t\n\nx\n\ny\n",
    }
    files.update(
        {k.replace("__", "/").replace("_dot_", "."): v for k, v in over.items()}
    )
    for rel, text in files.items():
        path = root / rel
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, encoding="utf-8")


def run(root: Path, flag: str = "--check") -> subprocess.CompletedProcess:
    """Run the tool on the sample."""
    return subprocess.run(
        [sys.executable, "-I", str(TOOL), flag, "--root", str(root)],
        capture_output=True,
        text=True,
        check=False,
    )


class CheckTests(unittest.TestCase):
    """One test for each failure of the check."""

    def sample(self, **over: str) -> Path:
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        root = Path(tmp.name)
        make(root, **over)
        return root

    def good(self) -> Path:
        root = self.sample()
        self.assertEqual(run(root, "--write").returncode, 0)
        return root

    def test_clean_sample_passes(self) -> None:
        root = self.good()
        self.assertEqual(run(root).returncode, 0)

    def test_function_without_entry_fails(self) -> None:
        root = self.sample(src__adaptive_dot_rs=SRC + "pub fn gamma() {}\n")
        out = run(root)
        self.assertEqual(out.returncode, 1)
        self.assertIn("gamma", out.stderr)

    def test_incomplete_function_needs_gap_line(self) -> None:
        funcs = FUNCS.replace(
            'locator = "p. 1", read = "direct"', 'locator = "missing", read = "none"'
        )
        root = self.sample(docs__bibliography__functions_dot_toml=funcs)
        out = run(root)
        self.assertEqual(out.returncode, 1)
        self.assertIn("beta: not complete", out.stderr)

    def test_complete_function_in_gap_list_fails(self) -> None:
        root = self.sample()
        (root / "docs/missing-citations.txt").write_text(
            "alpha\twrong\n", encoding="utf-8"
        )
        (root / "docs/bibliography/first-gaps.txt").write_text(
            "alpha\twrong\n", encoding="utf-8"
        )
        out = run(root)
        self.assertEqual(out.returncode, 1)
        self.assertIn("alpha: complete but in", out.stderr)

    def test_gap_not_in_first_gaps_fails(self) -> None:
        funcs = FUNCS.replace(
            'locator = "p. 1", read = "direct"', 'locator = "missing", read = "none"'
        )
        root = self.sample(docs__bibliography__functions_dot_toml=funcs)
        (root / "docs/missing-citations.txt").write_text(
            "beta\tnot read\n", encoding="utf-8"
        )
        out = run(root)
        self.assertEqual(out.returncode, 1)
        self.assertIn("not in first-gaps.txt", out.stderr)

    def test_unknown_name_fails(self) -> None:
        root = self.sample(
            docs__bibliography__functions_dot_toml=FUNCS
            + '\n["zeta"]\nkind = "definition"\nmethod = "docs/methods/adaptive.md#alpha"\n'
        )
        out = run(root)
        self.assertEqual(out.returncode, 1)
        self.assertIn("zeta: no such public function", out.stderr)

    def test_ref_without_work_fails(self) -> None:
        funcs = FUNCS.replace('work = "w1"', 'work = "nope"')
        out = run(self.sample(docs__bibliography__functions_dot_toml=funcs))
        self.assertEqual(out.returncode, 1)
        self.assertIn("'nope'", out.stderr)

    def test_via_without_work_fails(self) -> None:
        funcs = FUNCS.replace('read = "direct"', 'read = "via"')
        root = self.sample(docs__bibliography__functions_dot_toml=funcs)
        self.assertIn("needs `via`", run(root).stderr)

    def test_missing_heading_fails(self) -> None:
        root = self.sample(docs__methods__adaptive_dot_md="# M\n\n## alpha\n")
        self.assertIn("beta: write a section", run(root).stderr)

    def test_direct_ref_without_locator_fails(self) -> None:
        root = self.sample(
            docs__bibliography__functions_dot_toml=FUNCS.replace('"p. 1"', '"missing"')
        )
        self.assertIn("needs a locator", run(root).stderr)

    def test_stale_generated_file_fails(self) -> None:
        root = self.good()
        (root / "docs/bibliography/works.bib").write_text("old\n", encoding="utf-8")
        out = run(root)
        self.assertEqual(out.returncode, 1)
        self.assertIn("works.bib: differs", out.stderr)

    def test_spec_read_above_register_fails(self) -> None:
        root = self.good()
        spec = root / "spec"
        spec.mkdir()
        (spec / "s.yaml").write_text(
            'citations:\n  - source: "x"\n    work: w1\n    read: direct\n',
            encoding="utf-8",
        )
        funcs = FUNCS.replace('read = "direct"', 'read = "none"').replace(
            '"p. 1"', '"missing"'
        )
        (root / "docs/bibliography/functions.toml").write_text(funcs, encoding="utf-8")
        self.assertIn("says more than the register", run(root).stderr)


if __name__ == "__main__":
    unittest.main()
