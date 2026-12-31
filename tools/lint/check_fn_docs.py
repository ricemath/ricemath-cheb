"""Check the required rustdoc sections of public functions in src/**/*.rs."""

from __future__ import annotations

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
REQUIRED = {"Usage", "Examples", "See also"}
PUBLIC_FN = re.compile(r"\bpub\s+(?:(?:const|async|unsafe|extern)\s+)*fn\s+(\w+)")


def mask_rust(text: str) -> str:
    """Hide comments and literals, but keep newlines and character offsets."""
    pattern = re.compile(r'//[^\n]*|/\*|(?:br|r)(\#*)"|\'(?:\\.|[^\'\\\n])\'|"(?:\\.|[^"\\])*"')
    masked = list(text)
    pos = 0
    while match := pattern.search(text, pos):
        start, end = match.span()
        fragment = match[0]
        if fragment == "/*":
            depth = 1
            while depth and end < len(text):
                pair = text[end:end + 2]
                if pair == "/*":
                    depth += 1
                    end += 2
                elif pair == "*/":
                    depth -= 1
                    end += 2
                else:
                    end += 1
        elif match[1] is not None:
            close = text.find('"' + match[1], end)
            end = len(text) if close < 0 else close + 1 + len(match[1])
        masked[start:end] = ["\n" if char == "\n" else " " for char in text[start:end]]
        pos = end
    return "".join(masked)


def doc_block(text: str, masked: str, start: int) -> str:
    """Read the outer line docs before an item, across item attributes."""
    end = start
    while True:
        end = len(text[:end].rstrip())
        if end == 0 or masked[end - 1] != "]":
            break
        depth = 1
        cursor = end - 1
        while cursor and depth:
            cursor -= 1
            if masked[cursor] == "]":
                depth += 1
            elif masked[cursor] == "[":
                depth -= 1
        prefix = masked[:cursor].rstrip()
        if not prefix.endswith("#"):
            break
        end = len(prefix) - 1
    docs = []
    for raw_line in reversed(text[:end].splitlines()):
        line = raw_line.strip()
        if not line:
            continue
        if not line.startswith("///") or line.startswith("////"):
            break
        docs.append(line[3:].lstrip())
    return "\n".join(reversed(docs))


def headings(docs: str) -> set[str]:
    """Find section headings outside fenced examples."""
    found = set()
    fence = ""
    for line in docs.splitlines():
        if match := re.match(r"^\s*(`{3,}|~{3,})", line):
            marker = match[1]
            if not fence:
                fence = marker
            elif marker[0] == fence[0] and len(marker) >= len(fence):
                fence = ""
        elif not fence and (match := re.fullmatch(r"# (Usage|Examples|See also|Errors)\s*", line)):
            found.add(match[1])
    return found


def returns_result(masked: str, start: int) -> bool:
    """Check the return type after the function's balanced parameter list."""
    cursor = start
    angles = 0
    while cursor < len(masked):
        char = masked[cursor]
        if char == "<":
            angles += 1
        elif char == ">" and masked[cursor - 1] != "-":
            angles -= 1
        elif char == "(" and angles == 0:
            break
        cursor += 1
    depth = 1
    cursor += 1
    while cursor < len(masked) and depth:
        if masked[cursor] == "(":
            depth += 1
        elif masked[cursor] == ")":
            depth -= 1
        cursor += 1
    return bool(re.match(r"\s*->\s*(?:(?:::)?(?:\w+)::)*Result\s*<", masked[cursor:]))


def check_text(text: str, name: str) -> list[str]:
    """Return file:line diagnostics for functions with missing sections."""
    masked = mask_rust(text)
    faults = []
    for match in PUBLIC_FN.finditer(masked):
        required = REQUIRED | ({"Errors"} if returns_result(masked, match.end()) else set())
        missing = sorted(required - headings(doc_block(text, masked, match.start())))
        if missing:
            line = text.count("\n", 0, match.start()) + 1
            sections = ", ".join(f"# {section}" for section in missing)
            faults.append(f"{name}:{line}: {match[1]}: missing {sections}")
    return faults


def self_test() -> None:
    """Given sample Rust items, verify passing docs and each rejection case."""
    docs = "/// # Usage\n/// # Examples\n/// # See also\n"
    result = "pub fn sample<T: Fn() -> ()>(x: T) -> core::result::Result<(), E> {}"
    assert not check_text(docs + "pub fn sample() {}", "sample.rs")
    assert not check_text(docs + "/// # Errors\n" + result, "sample.rs")
    for section in sorted(REQUIRED):
        source = docs.replace(f"/// # {section}\n", "") + "pub fn sample() {}"
        assert check_text(source, "sample.rs") == [f"sample.rs:3: sample: missing # {section}"]
    assert check_text(docs + result, "sample.rs") == ["sample.rs:4: sample: missing # Errors"]
    assert check_text("pub fn bare() {}", "sample.rs") == [
        "sample.rs:1: bare: missing # Examples, # See also, # Usage",
    ]
    attributes = '#[must_use]\n#[cfg_attr(feature = "std", inline)]\n'
    assert not check_text(docs + attributes + "pub const fn sample() {}", "sample.rs")
    assert not check_text(docs + "pub fn sample(x: Result<(), E>) {}", "sample.rs")
    assert not check_text(docs + "pub fn sample<T: Fn() -> Result<(), E>>(x: T) {}", "s")
    assert not check_text(docs + "pub fn sample() -> T where T: Fn() -> Result<(), E> {}", "s")
    assert not check_text("pub(crate) fn internal() {}\nfn private() {}", "sample.rs")
    ignored = """// pub fn comment() {}
/* outer /* pub fn nested() {} */ */
const S: &str = "pub fn string() {}";
const R: &str = r##"pub fn raw() {}"##;
"""
    assert not check_text(ignored, "sample.rs")
    assert check_text(ignored + "pub fn real() {}", "sample.rs") == [
        "sample.rs:5: real: missing # Examples, # See also, # Usage",
    ]
    fenced = "/// ```rust\n" + docs + "/// ```\n"
    assert check_text(fenced + "pub fn sample() {}", "sample.rs")
    assert check_text(docs + "pub\nasync fn sample()\n-> Result<(), E> {}", "sample.rs") == [
        "sample.rs:4: sample: missing # Errors",
    ]
    assert check_text(docs + "pub fn first() {}\npub fn second() {}", "sample.rs") == [
        "sample.rs:5: second: missing # Examples, # See also, # Usage",
    ]
    print("function docs self-test: ok")


def main() -> int:
    """Check the crate, or run the focused regression cases."""
    if sys.argv[1:] == ["--self-test"]:
        self_test()
        return 0
    faults = []
    for path in sorted((ROOT / "src").rglob("*.rs")):
        # Generated forms inherit the documentation of their plain function.
        if path.parent.name == "generated":
            continue
        text = path.read_text(encoding="utf-8")
        faults.extend(check_text(text, path.relative_to(ROOT).as_posix()))
    for fault in faults:
        print(fault)
    if not faults:
        print("function docs: ok")
    return int(bool(faults))


if __name__ == "__main__":
    sys.exit(main())
