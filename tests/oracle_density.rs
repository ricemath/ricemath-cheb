//! Fast checks for the oracle command. No oracle packages are needed.
use std::process::Command;

#[test]
fn density_grids_and_output_guard() {
    // Given the generator, when grids and arguments are refined, then inputs stay nested and output is safe.
    let script = r#"
import argparse, ast, os, tempfile
from pathlib import Path
__file__ = str(Path("tools/oracle/gen_fixtures.py").resolve())
source = Path(__file__).read_text()
tree = ast.parse(source)
names = {"dense_grid", "parse_args"}
selected = [n for n in tree.body if isinstance(n, ast.FunctionDef) and n.name in names]
assert len(selected) == len(names), "density helpers are missing"
exec(compile(ast.Module(body=selected, type_ignores=[]), "generator", "exec"))
for values in ([1, 2, 3, 9], [-1.0, 0.0, 0.25, 1.0], [1], [0.0]):
    assert dense_grid(values, 1) == values
    for density in (2, 10):
        got = dense_grid(values, density)
        assert set(values) <= set(got)
        assert len(got) == len(set(got))
        assert min(got) == min(values) and max(got) == max(values)
        available = max(values) - min(values) + 1 if isinstance(values[0], int) else float("inf")
        expected = 1 if len(values) == 1 else min(density * len(values), available)
        assert len(got) == expected, (values, density, got)
        if isinstance(values[0], int):
            assert all(isinstance(x, int) for x in got)
assert parse_args(["--date", "2026-11-30"]).density == 1
with tempfile.TemporaryDirectory() as tmp:
    alias = Path(tmp) / "alias"
    alias.symlink_to(Path("tests/fixtures").resolve(), target_is_directory=True)
    for extra in (["--density", "0"], ["--density", "-2"], ["--density", "1.5"],
                  ["--density", "10"], ["--density", "10", "--out", "tests/fixtures"],
                  ["--density", "10", "--out", str(alias)],
                  ["--density", "10", "--out", "tests/fixtures/child"]):
        try:
            parse_args(["--date", "2026-11-30", *extra])
        except SystemExit as error:
            assert error.code == 2
        else:
            raise AssertionError(extra)
    assert parse_args(["--date", "2026-11-30", "--density", "10", "--out", tmp]).density == 10
assert "--density" in Path("tools/oracle/README.md").read_text()
assert "--out" in Path("tools/oracle/README.md").read_text()
"#;
    let output = Command::new("python3")
        .args(["-I", "-c", script])
        .output()
        .expect("python3 is required by the project gate");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}
