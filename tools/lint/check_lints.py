"""Check lint standard v1 and its recorded exceptions with the standard library."""

from __future__ import annotations

import argparse
import json
import os
import re
import shutil
import subprocess
import tempfile
import tokenize
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
SKIP = {"target", ".git", "node_modules", "__pycache__"}
GROUP = '{ level = "deny", priority = -1 }'
RUST = [
    "missing_docs",
    "missing_debug_implementations",
    "unreachable_pub",
    "trivial_casts",
    "trivial_numeric_casts",
    "unused_qualifications",
    "unsafe_op_in_unsafe_fn",
]
CLIPPY = [
    "allow_attributes",
    "allow_attributes_without_reason",
    "cognitive_complexity",
    "dbg_macro",
    "expect_used",
    "float_cmp_const",
    "indexing_slicing",
    "lossy_float_literal",
    "multiple_unsafe_ops_per_block",
    "panic",
    "print_stderr",
    "print_stdout",
    "std_instead_of_core",
    "todo",
    "undocumented_unsafe_blocks",
    "unimplemented",
    "unreachable",
    "unwrap_used",
]
TABLES = {
    "rust": f"rust_2018_idioms = {GROUP}\n" + "".join(f'{x} = "deny"\n' for x in RUST),
    "clippy": f'all = {GROUP}\npedantic = {GROUP}\nmany_single_char_names = "allow"\n'
    + "".join(f'{x} = "deny"\n' for x in CLIPPY),
}
TEXTS = {
    ".cargo/config.toml": """[env]
CLIPPY_CONF_DIR = { value = "tools/lint", relative = true }
""",
    "tools/lint/clippy.toml": """cognitive-complexity-threshold = 20
too-many-lines-threshold = 80
too-many-arguments-threshold = 8
allow-unwrap-in-tests = true
allow-expect-in-tests = true
allow-panic-in-tests = true
allow-indexing-slicing-in-tests = true
allow-print-in-tests = true
""",
    "tools/lint/ruff.toml": (
        "line-length = 100\n"
        "\n"
        "[lint]\n"
        'select = ["ALL"]\n'
        'ignore = ["D203", "D213", "COM812", "ISC001", "N802", "N803", "N806", "PLR20'
        '04", "CPY001", "INP001", "S101", "T201"]\n'
    ),
    "tools/lint/clang-tidy.yaml": (
        "Checks: '-*,bugprone-*,cert-*,clang-analyzer-*,performance-*,portability-*,r"
        "eadability-*,-bugprone-easily-swappable-parameters,-readability-identifier-l"
        "ength,-readability-magic-numbers,-readability-math-missing-parentheses,-read"
        "ability-uppercase-literal-suffix,-cert-err33-c,-clang-analyzer-security.inse"
        "cureAPI.DeprecatedOrUnsafeBufferHandling'\n"
        "WarningsAsErrors: '*'\n"
        "HeaderFilterRegex: 'capi/'\n"
        "CheckOptions:\n"
        "  readability-function-cognitive-complexity.Threshold: 20\n"
        "  readability-function-size.LineThreshold: 80\n"
    ),
}
TSCONFIG = json.loads(
    '{"compilerOptions":{"strict":true,"allowJs":true,"checkJs":true,"noEmit":true,"n'
    'oUnusedLocals":true,"noUnusedParameters":true,"noImplicitReturns":true,"noFallth'
    'roughCasesInSwitch":true,"exactOptionalPropertyTypes":true,"noImplicitOverride":'
    'true,"target":"es2022","lib":["es2022","dom"],"module":"nodenext","moduleResolut'
    'ion":"nodenext","types":[]},"include":["../../wasm/js/*.js","../../wasm/js/*.d.t'
    's"]}'
)


def lines(text: str) -> list[str]:
    """Remove blank lines and full-line comments."""
    return [
        line.rstrip()
        for line in text.splitlines()
        if line.strip() and not line.lstrip().startswith("#")
    ]


def files(root: Path) -> list[Path]:
    """List source files without build or dependency trees."""
    found = []
    for directory, children, names in os.walk(root):
        children[:] = sorted(set(children) - SKIP)
        found.extend(Path(directory) / name for name in sorted(names))
    return found


def rust_mask(text: str) -> str:
    """Mask comments and string contents, with byte positions kept for attributes."""
    pattern = r"//[^\n]*|/\*|r(\#*)\"|'(?:\\.|[^'\\\n])'|\"(?:\\.|[^\"\\])*\""
    masked = list(text)
    pos = 0
    while match := re.search(pattern, text[pos:]):
        start, end = pos + match.start(), pos + match.end()
        fragment = text[start:end]
        if fragment == "/*":
            depth = 1
            while depth and end < len(text):
                if text[end : end + 2] == "/*":
                    depth += 1
                    end += 2
                elif text[end : end + 2] == "*/":
                    depth -= 1
                    end += 2
                else:
                    end += 1
        elif fragment.startswith("r"):
            stop = '"' + match[1]
            close = text.find(stop, end)
            end = len(text) if close < 0 else close + len(stop)
        masked[start:end] = ["\n" if char == "\n" else " " for char in text[start:end]]
        pos = end
    return "".join(masked)


def exceptions(text: str) -> tuple[int, list[str]]:
    """Count expected lint names and find forbidden or undocumented attributes."""
    masked = rust_mask(text)
    count = 0
    faults = []
    for match in re.finditer(r"#\s*!?\s*\[", masked):
        end = masked.find("]", match.end())
        attr = masked[match.end() : end]
        original = text[match.end() : end]
        if re.search(r"\ballow\s*\(", attr):
            faults.append("allow attribute is forbidden")
        for expect in re.finditer(r"\bexpect\s*\(([^)]*)\)", attr):
            body = expect[1]
            before = body.split("reason", 1)[0]
            count += len(re.findall(r"[A-Za-z_]\w*(?:::\w+)*", before))
            original_body = original[expect.start(1) : expect.end(1)]
            if not re.search(r'\breason\s*=\s*"', original_body):
                faults.append("expect attribute needs a reason")
    return count, faults


def check(root: Path) -> list[str]:
    """Return one path and fault for each violation."""
    faults = []

    def fault(path: str, message: str) -> None:
        faults.append(f"check_lints: {path}: {message}")

    def read(path: str) -> str:
        try:
            return (root / path).read_text(encoding="utf-8")
        except OSError as error:
            fault(path, str(error))
            return ""

    def toml(path: str) -> dict:
        try:
            return tomllib.loads(read(path))
        except tomllib.TOMLDecodeError as error:
            fault(path, str(error))
            return {}

    def check_config() -> None:
        """Check the standard configuration files."""
        cargo = toml("Cargo.toml")
        for name, expected in TABLES.items():
            if cargo.get("workspace", {}).get("lints", {}).get(name) != tomllib.loads(expected):
                fault("Cargo.toml", f"workspace.lints.{name} differs from standard")
            block = re.search(
                rf"(?m)^\[workspace\.lints\.{name}\]\s*\n([^\[]*)", read("Cargo.toml")
            )
            if not block or lines(block[1]) != lines(expected):
                fault("Cargo.toml", f"workspace.lints.{name} lines differ from standard")
        for path in paths:
            if path.name == "Cargo.toml":
                name = path.relative_to(root).as_posix()
                if toml(name).get("lints") != {"workspace": True}:
                    fault(name, "use only [lints] workspace = true")
        if not re.search(r"#!\[forbid\(unsafe_code\)\]", rust_mask(read("src/lib.rs"))):
            fault("src/lib.rs", "missing forbid(unsafe_code)")
        for path, expected in TEXTS.items():
            if lines(read(path)) != lines(expected):
                fault(path, "configuration differs from standard")
        try:
            if json.loads(read("tools/lint/tsconfig.lint.json")) != TSCONFIG:
                fault("tools/lint/tsconfig.lint.json", "configuration differs from standard")
        except json.JSONDecodeError as error:
            fault("tools/lint/tsconfig.lint.json", str(error))

    def check_comments(path: Path, name: str) -> None:
        """Reject Python suppression comments."""
        try:
            with path.open("rb") as stream:
                if any(
                    token.type == tokenize.COMMENT
                    and re.search(r"#\s*noqa\b", token.string, re.IGNORECASE)
                    for token in tokenize.tokenize(stream.readline)
                ):
                    fault(name, "noqa comment is forbidden")
        except (SyntaxError, tokenize.TokenError) as error:
            fault(name, str(error))

    def scan_sources() -> tuple[dict[str, int], list[str]]:
        """Count exceptions and collect Python paths."""
        actual = {}
        python_files = []
        for path in paths:
            name = path.relative_to(root).as_posix()
            if path.suffix not in {
                ".rs",
                ".py",
                ".c",
                ".h",
                ".cpp",
                ".cc",
                ".hpp",
                ".js",
                ".mjs",
                ".ts",
            }:
                continue
            text = read(name)
            count = 0
            if path.suffix == ".rs":
                count, errors = exceptions(text)
                for error in errors:
                    fault(name, error)
            if path.suffix == ".py":
                if name.startswith(("tools/", "tests/")):
                    python_files.append(name)
                check_comments(path, name)
            else:
                count += len(
                    re.findall(r"\bNOLINT(?:NEXTLINE)?\b|\bcppcheck-suppress\b|//\s*nolint:", text)
                )
            if count:
                actual[name] = count
        return actual, python_files

    def check_baseline(actual: dict[str, int]) -> None:
        """Compare exception counts with their baseline."""
        baseline = {}
        for line in lines(read("tools/lint/baseline.txt")):
            fields = line.split()
            if (
                len(fields) != 2
                or not fields[1].isdigit()
                or int(fields[1]) < 1
                or fields[0] in baseline
            ):
                fault("tools/lint/baseline.txt", f"invalid or duplicate entry: {line}")
            else:
                baseline[fields[0]] = int(fields[1])
        for name in sorted(actual.keys() | baseline.keys()):
            if actual.get(name, 0) != baseline.get(name, 0):
                fault(
                    name,
                    f"exception count {actual.get(name, 0)} differs from baseline {baseline.get(name, 0)}",
                )

    def check_ruff(python_files: list[str]) -> None:
        """Compare Ruff findings with the recorded pairs."""
        ruff = toml("tools/lint/ruff-baseline.toml")
        ignores = ruff.get("lint", {}).get("extend-per-file-ignores", {})
        if (
            set(ruff) != {"extend", "lint"}
            or ruff.get("extend") != "ruff.toml"
            or set(ruff.get("lint", {})) != {"extend-per-file-ignores"}
            or not isinstance(ignores, dict)
            or any(
                not isinstance(codes, list)
                or not all(isinstance(code, str) for code in codes)
                or len(codes) != len(set(codes))
                for codes in ignores.values()
            )
        ):
            fault("tools/lint/ruff-baseline.toml", "invalid baseline structure")
        elif executable := shutil.which("ruff"):
            result = subprocess.run(
                [
                    executable,
                    "check",
                    "--config",
                    "tools/lint/ruff.toml",
                    "--output-format",
                    "json",
                    *python_files,
                ],
                cwd=root,
                capture_output=True,
                text=True,
                check=False,
            )
            if result.returncode not in {0, 1}:
                fault("tools/lint/ruff-baseline.toml", f"ruff failed: {result.stderr.strip()}")
                return
            try:
                observed = {
                    (Path(item["filename"]).relative_to(root).as_posix(), item["code"])
                    for item in json.loads(result.stdout)
                }
                recorded = {(name, code) for name, codes in ignores.items() for code in codes}
                if observed != recorded:
                    fault(
                        "tools/lint/ruff-baseline.toml",
                        f"ruff pairs differ: {sorted(observed ^ recorded)}",
                    )
            except (ValueError, KeyError, TypeError) as error:
                fault("tools/lint/ruff-baseline.toml", f"ruff failed: {error}")

    paths = files(root)
    check_config()
    actual, python_files = scan_sources()
    check_baseline(actual)
    check_ruff(python_files)
    if not faults:
        print(f"lint standard v1: ok, {sum(actual.values())} baseline exceptions")
    return faults


def self_test() -> bool:
    """Prove that a clean copy passes and each required mutation fails."""
    parser_cases = [
        ("#[cfg_attr(test, allow(dead_code))]", (0, ["allow attribute is forbidden"])),
        ("#[expect(dead_code)]", (1, ["expect attribute needs a reason"])),
        ('#[expect(dead_code, clippy::panic, reason = "test")]', (2, [])),
        ('// #[allow(dead_code)]\nconst TEXT: &str = r#"#[allow(dead_code)]"#;', (0, [])),
        ("const QUOTE: char = '\"'; #[allow(dead_code)]", (0, ["allow attribute is forbidden"])),
    ]
    for text, expected in parser_cases:
        if exceptions(text) != expected:
            print("check_lints: src: attribute parser self-test failed")
            return False
    with tempfile.TemporaryDirectory(prefix="cheb-lint-") as directory:
        root = Path(directory) / "repo"
        shutil.copytree(ROOT, root, ignore=shutil.ignore_patterns(*SKIP))
        if faults := check(root):
            print("\n".join(faults))
            return False
        cases = [
            ("src/lib.rs", lambda text: text + "\n#[allow(dead_code)]\nfn lint_probe() {}\n"),
            ("Cargo.toml", lambda text: text.replace(f"pedantic = {GROUP}", 'pedantic = "warn"')),
            (
                "src/lib.rs",
                lambda text: (
                    text + '\n#[expect(clippy::unwrap_used, reason = "x")]\nfn lint_probe() {}\n'
                ),
            ),
        ]
        for name, mutate in cases:
            path = root / name
            original = path.read_text(encoding="utf-8")
            path.write_text(mutate(original), encoding="utf-8")
            rejected = bool(check(root))
            path.write_text(original, encoding="utf-8")
            if not rejected:
                print(f"check_lints: {name}: self-test mutation was accepted")
                return False
    print("lint standard v1: self-test ok (3 mutations rejected)")
    return True


def main() -> int:
    """Run the checker and optional isolated mutation tests."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    faults = check(ROOT)
    for fault in faults:
        print(fault)
    if faults:
        return 1
    return int(args.self_test and not self_test())


if __name__ == "__main__":
    raise SystemExit(main())
