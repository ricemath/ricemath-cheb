//! Fast checks for the oracle command. No oracle packages are needed.
use std::process::Command;

mod tool_present;

const ORACLE_CHECK_SCRIPT: &str = r##"
import argparse, ast, os, tempfile, __future__
from collections import namedtuple
FixtureHeader = namedtuple("FixtureHeader", "versions what columns rules notes")
from pathlib import Path
__file__ = str(Path("tools/oracle/gen_fixtures.py").resolve())
source = Path(__file__).read_text()
tree = ast.parse(source)
names = {"dense_grid", "dense_sets", "dense_pairs", "dense_intervals", "parse_args", "write", "error_ratio"}
selected = [n for n in tree.body if isinstance(n, ast.FunctionDef) and n.name in names]
assert len(selected) == len(names), "density helpers are missing"
exec(compile(ast.Module(body=selected, type_ignores=[]), "generator", "exec", flags=__future__.annotations.compiler_flag))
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
assert error_ratio(0.0, 0.0) == 0.0
assert error_ratio(1.0, 2.0) == 0.5
try:
    error_ratio(1.0, 0.0)
except SystemExit:
    pass
else:
    raise AssertionError("a zero tolerance accepted a nonzero error")
DENSITY = 1
cases = [("mixed", 1), ("mixed", 50), ("unit", 2), ("unit", 9)]
assert dense_sets(cases) == cases
assert dense_pairs(5, 3) == [(5, 3)]
assert dense_intervals([(-1.0, 1.0)]) == [(-1.0, 1.0)]
DENSITY = 10
assert set(cases) <= set(dense_sets(cases))
assert len(dense_sets(cases)) == 28
for na, nb in ((1, 1), (5, 3), (16, 16)):
    pairs = dense_pairs(na, nb)
    assert (na, nb) in pairs and len(pairs) == len(set(pairs))
    assert len(pairs) == min(20, na * nb)
intervals = dense_intervals([(-1.0, 1.0)])
assert len(intervals) == 20 and (-1.0, 1.0) in intervals
assert all(a < b for a, b in intervals)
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
    for link in (os.symlink, os.link):
        if link == os.link:
            # A temporary repository keeps both hardlink ends on the same filesystem.
            original_file = __file__
            __file__ = str(Path(tmp) / "tools/oracle/gen_fixtures.py")
            protected = Path(tmp) / "tests/fixtures"
            protected.mkdir(parents=True)
            (protected / "points.tsv").write_bytes(Path("tests/fixtures/points.tsv").read_bytes())
        else:
            protected = Path("tests/fixtures").resolve()
        output = Path(tmp) / link.__name__
        output.mkdir()
        link(protected / "points.tsv", output / "points.tsv")
        try:
            parse_args(["--date", "2026-11-30", "--density", "10", "--out", str(output)])
        except SystemExit as error:
            assert error.code == 2
        else:
            raise AssertionError("fixture file alias accepted")
        if link == os.link:
            __file__ = original_file
    # Given each committed fixture, when density is 1, then writing preserves every byte.
    for fixture in Path("tests/fixtures").glob("*.tsv"):
        original = fixture.read_text()
        lines = original.splitlines()
        GENERATOR_VERSION, versions = lines[0].split("gen_fixtures.py ", 1)[1].split("; ", 1)
        what = lines[1].removeprefix("# file: ").rsplit("; ", 1)[0]
        DPS = int(lines[2].split(" at ")[1].split()[0])
        rules, notes = [], []
        index = 3
        while lines[index].startswith("# "):
            if lines[index].startswith("# note: "):
                notes.append(lines[index][8:])
            else:
                rules.append(lines[index][2:])
            index += 1
        columns = lines[index].split("\t")
        rows = [line.split("\t") for line in lines[index + 1:]]
        output = Path(tmp) / fixture.name
        DENSITY = 1
        write(output, FixtureHeader(versions, what, columns, rules, notes), rows)
        assert output.read_bytes() == fixture.read_bytes(), fixture
        DENSITY = 10
        write(output, FixtureHeader(versions, what, columns, rules, notes), rows)
        assert output.read_text().replace("# density: 10\n", "", 1) == original
assert "--density" in Path("tools/oracle/README.md").read_text()
assert "--out" in Path("tools/oracle/README.md").read_text()
"##;

#[test]
fn density_grids_and_output_guard() {
    // Given the generator, when grids and arguments are refined, then inputs stay nested and output is safe.
    if !tool_present::tool_present("python3", "--version") {
        return;
    }
    let output = match Command::new("python3")
        .args(["-I", "-c", ORACLE_CHECK_SCRIPT])
        .output()
    {
        Ok(result) => result,
        Err(error) => {
            eprintln!("SKIP: python3 cannot start: {error}");
            return;
        }
    };
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}
