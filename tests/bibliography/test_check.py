"""Each failure of tools/bibliography.py --check, proved on a small sample repository."""

import contextlib
import importlib.util
import io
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


class Result:
    """Exit code and error text of one run of the tool."""

    def __init__(self, returncode: int, stderr: str) -> None:
        """Keep the exit code and the error text."""
        self.returncode = returncode
        self.stderr = stderr


def run(root: Path, flag: str = "--check") -> Result:
    """Run the tool on the sample, in this process, and capture its error text."""
    spec = importlib.util.spec_from_file_location("bibliography_tool", TOOL)
    if spec is None or spec.loader is None:
        message = f"cannot load {TOOL}"
        raise ImportError(message)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    err = io.StringIO()
    with contextlib.redirect_stderr(err), contextlib.redirect_stdout(io.StringIO()):
        code = module.main([flag, "--root", str(root)])
    return Result(code, err.getvalue())


class CheckTests(unittest.TestCase):
    """One test for each failure of the check."""

    def sample(self, **over: str) -> Path:
        """Make a sample repository with the files in `over` replaced."""
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        root = Path(tmp.name)
        make(root, **over)
        return root

    def good(self) -> Path:
        """Make a sample repository that passes the check."""
        root = self.sample()
        assert run(root, "--write").returncode == 0
        return root

    def test_clean_sample_passes(self) -> None:
        """Check: clean sample passes."""
        root = self.good()
        assert run(root).returncode == 0

    def test_function_without_entry_fails(self) -> None:
        """Check: function without entry fails."""
        root = self.sample(src__adaptive_dot_rs=SRC + "pub fn gamma() {}\n")
        out = run(root)
        assert out.returncode == 1
        assert "gamma" in out.stderr

    def test_incomplete_function_needs_gap_line(self) -> None:
        """Check: incomplete function needs gap line."""
        funcs = FUNCS.replace(
            'locator = "p. 1", read = "direct"', 'locator = "missing", read = "none"'
        )
        root = self.sample(docs__bibliography__functions_dot_toml=funcs)
        out = run(root)
        assert out.returncode == 1
        assert "beta: not complete" in out.stderr

    def test_complete_function_in_gap_list_fails(self) -> None:
        """Check: complete function in gap list fails."""
        root = self.sample()
        (root / "docs/missing-citations.txt").write_text(
            "alpha\twrong\n", encoding="utf-8"
        )
        (root / "docs/bibliography/first-gaps.txt").write_text(
            "alpha\twrong\n", encoding="utf-8"
        )
        out = run(root)
        assert out.returncode == 1
        assert "alpha: complete but in" in out.stderr

    def test_gap_not_in_first_gaps_fails(self) -> None:
        """Check: gap not in first gaps fails."""
        funcs = FUNCS.replace(
            'locator = "p. 1", read = "direct"', 'locator = "missing", read = "none"'
        )
        root = self.sample(docs__bibliography__functions_dot_toml=funcs)
        (root / "docs/missing-citations.txt").write_text(
            "beta\tnot read\n", encoding="utf-8"
        )
        out = run(root)
        assert out.returncode == 1
        assert "not in first-gaps.txt" in out.stderr

    def test_unknown_name_fails(self) -> None:
        """Check: unknown name fails."""
        root = self.sample(
            docs__bibliography__functions_dot_toml=FUNCS
            + '\n["zeta"]\nkind = "definition"\nmethod = "docs/methods/adaptive.md#alpha"\n'
        )
        out = run(root)
        assert out.returncode == 1
        assert "zeta: no such public function" in out.stderr

    def test_ref_without_work_fails(self) -> None:
        """Check: ref without work fails."""
        funcs = FUNCS.replace('work = "w1"', 'work = "nope"')
        out = run(self.sample(docs__bibliography__functions_dot_toml=funcs))
        assert out.returncode == 1
        assert "'nope'" in out.stderr

    def test_via_without_work_fails(self) -> None:
        """Check: via without work fails."""
        funcs = FUNCS.replace('read = "direct"', 'read = "via"')
        root = self.sample(docs__bibliography__functions_dot_toml=funcs)
        assert "needs `via`" in run(root).stderr

    def test_missing_heading_fails(self) -> None:
        """Check: missing heading fails."""
        root = self.sample(docs__methods__adaptive_dot_md="# M\n\n## alpha\n")
        assert "beta: write a section" in run(root).stderr

    def test_direct_ref_without_locator_fails(self) -> None:
        """Check: direct ref without locator fails."""
        root = self.sample(
            docs__bibliography__functions_dot_toml=FUNCS.replace('"p. 1"', '"missing"')
        )
        assert "needs a locator" in run(root).stderr

    def test_check_writes_the_files_that_are_not_in_git(self) -> None:
        """Check: works.bib is written, not compared."""
        root = self.good()
        (root / "docs/bibliography/works.bib").write_text("old\n", encoding="utf-8")
        assert run(root).returncode == 0
        text = (root / "docs/bibliography/works.bib").read_text(encoding="utf-8")
        assert text != "old\n"

    def test_spec_read_above_register_fails(self) -> None:
        """Check: spec read above register fails."""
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
        assert "says more than the register" in run(root).stderr


if __name__ == "__main__":
    unittest.main()
