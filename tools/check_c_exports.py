"""Check that the C header and the exported rm_ functions name the same routines.

Usage: python3 -I tools/check_c_exports.py <static library> <header> [<header> ...]

Exports come from `nm -g --defined-only <library>`: each symbol of type T whose
name starts with rm_ (on macOS one leading underscore is removed first).
Declarations come from the headers: comments, preprocessor lines and typedef
statements are removed, and so is the text inside braces (struct fields and
function bodies). A name counts when it is the identifier directly before the
first file-level "(" of a declaration that does not use "static" and that
starts with rm_.

Exit 0 when both lists are equal and not empty. Exit 1 on any difference, an
empty list, a missing nm, or a bad argument. Standard library only.
"""

import re
import subprocess
import sys
from pathlib import Path

PREFIX = "rm_"
EXTERN_C = re.compile(r'extern\s+"C"\s*\{')
TYPEDEF = re.compile(r"typedef\b")
STATIC = re.compile(r"\bstatic\b")
IDENTIFIER_AT_END = re.compile(r"([A-Za-z_]\w*)$")


class CheckError(Exception):
    """A failure that makes the check exit 1, with its message."""


def strip_comments(text: str) -> str:
    """Return the text with C block comments and line comments replaced by spaces."""
    text = re.sub(r"/\*.*?\*/", " ", text, flags=re.DOTALL)
    return re.sub(r"//[^\n]*", " ", text)


def strip_preprocessor(text: str) -> str:
    """Remove preprocessor lines, including lines continued with a backslash."""
    kept = []
    continued = False
    for line in text.split("\n"):
        if continued or line.lstrip().startswith("#"):
            continued = line.rstrip().endswith("\\")
            kept.append("")
        else:
            kept.append(line)
    return "\n".join(kept)


def top_level_statements(text: str) -> list[str]:
    """Split the text at file-level semicolons, dropping everything inside braces."""
    statements = []
    current = []
    depth = 0
    for char in text:
        if char == "{":
            depth += 1
        elif char == "}":
            depth = max(0, depth - 1)
        elif depth == 0:
            if char == ";":
                statements.append("".join(current))
                current = []
            else:
                current.append(char)
    return statements


def function_name(statement: str) -> str | None:
    """Return the rm_ name directly before the first file-level "(", or None."""
    depth = 0
    for index, char in enumerate(statement):
        if char == "(" and depth == 0:
            prefix = statement[:index].rstrip()
            match = IDENTIFIER_AT_END.search(prefix)
            if match is None:
                return None
            name = match.group(1)
            if not name.startswith(PREFIX) or not prefix[: match.start()].strip():
                return None
            return name
        if char == "(":
            depth += 1
        elif char == ")":
            depth = max(0, depth - 1)
    return None


def declared_names(text: str) -> set[str]:
    """Return the set of rm_ function names declared at file level in one header's text."""
    text = strip_preprocessor(strip_comments(text))
    # The braces of extern "C" wrap declarations; they are not a body to skip.
    text = EXTERN_C.sub(" ", text)
    names = set()
    for statement in top_level_statements(text):
        flat = " ".join(statement.split())
        if not flat or TYPEDEF.match(flat) or STATIC.search(flat):
            continue
        name = function_name(flat)
        if name is not None:
            names.add(name)
    return names


def exported_names(library: str, nm: str = "nm") -> set[str]:
    """Return the set of rm_ names of type T defined in the static library."""
    options = {
        "args": [nm, "-g", "--defined-only", library],
        "capture_output": True,
        "text": True,
    }
    try:
        result = subprocess.run(check=False, **options)
    except FileNotFoundError as error:
        message = "nm is missing"
        raise CheckError(message) from error
    if result.returncode != 0:
        message = "nm failed: " + result.stderr.strip()
        raise CheckError(message)
    names = set()
    for line in result.stdout.splitlines():
        parts = line.split()
        if len(parts) != 3 or parts[1] != "T":
            continue
        name = parts[2]
        if sys.platform == "darwin" and name.startswith("_"):
            name = name[1:]
        if name.startswith(PREFIX):
            names.add(name)
    return names


def compare(exported: set[str], declared: set[str]) -> list[str]:
    """Return the difference lines; an empty list when the two sets are equal."""
    problems = [
        "exported, not in the header: " + name for name in sorted(exported - declared)
    ]
    problems.extend(
        "in the header, not exported: " + name for name in sorted(declared - exported)
    )
    return problems


def read_declarations(headers: list[str]) -> set[str]:
    """Return the union of the declared names of the header files."""
    declared: set[str] = set()
    for header in headers:
        declared |= declared_names(Path(header).read_text(encoding="utf-8", errors="replace"))
    return declared


def run_check(library: str, headers: list[str]) -> list[str]:
    """Return the problem lines for the library and headers; raise CheckError on bad input."""
    exported = exported_names(library)
    declared = read_declarations(headers)
    if not exported:
        message = "no rm_ functions exported by " + library
        raise CheckError(message)
    if not declared:
        message = "no rm_ declarations in the headers"
        raise CheckError(message)
    return compare(exported, declared)


def main(argv: list[str]) -> int:
    """Run the check on the command-line arguments and return the exit status."""
    if len(argv) < 2:
        print("usage: check_c_exports.py <static library> <header> [<header> ...]", file=sys.stderr)
        return 1
    try:
        problems = run_check(argv[0], argv[1:])
    except (CheckError, OSError) as error:
        print("check_c_exports: " + str(error), file=sys.stderr)
        return 1
    for problem in problems:
        print(problem)
    if problems:
        return 1
    print("check_c_exports: header and exports are the same")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
