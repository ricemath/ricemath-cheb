#!/usr/bin/env python3
"""Check that the C header and the exported rm_ functions name the same routines.

Usage: python3 -I tools/check_c_exports.py <static library> <header> [<header> ...]

Exports come from `nm -g --defined-only <library>`: each symbol of type T whose
name starts with rm_ (on macOS one leading underscore is removed first).
Declarations come from the headers: comments, preprocessor lines, typedef
statements and everything inside braces (struct fields, extern blocks' bodies
are kept at file level) are removed; a name counts when it is the identifier
directly before the first top-level "(" of a file-level declaration that does
not use "static", and it starts with rm_.

Exit 0 when both lists are the same and not empty. Exit 1 on any difference,
an empty list, a missing nm, or a bad argument. Standard library only.
"""

import re
import subprocess
import sys

PREFIX = "rm_"


def strip_comments(text):
    text = re.sub(r"/\*.*?\*/", " ", text, flags=re.S)
    return re.sub(r"//[^\n]*", " ", text)


def strip_preprocessor(text):
    """Remove preprocessor directives, including lines continued with a backslash."""
    out = []
    continued = False
    for line in text.split("\n"):
        if continued or line.lstrip().startswith("#"):
            continued = line.rstrip().endswith("\\")
            out.append("")
        else:
            out.append(line)
    return "\n".join(out)


def declared_names(text):
    """Return the set of rm_ function names declared at file level in one header's text."""
    text = strip_preprocessor(strip_comments(text))
    # extern "C" { ... } wraps the declarations; its braces are not a body.
    text = re.sub(r'extern\s+"C"\s*\{', " ", text)
    statements = []
    current = []
    brace_depth = 0
    for ch in text:
        if ch == "{":
            brace_depth += 1
        elif ch == "}":
            brace_depth = max(0, brace_depth - 1)
        elif brace_depth == 0:
            if ch == ";":
                statements.append("".join(current))
                current = []
            else:
                current.append(ch)
    names = set()
    for statement in statements:
        statement = " ".join(statement.split())
        if not statement or re.match(r"typedef\b", statement):
            continue
        if re.search(r"\bstatic\b", statement):
            continue
        name = _function_name(statement)
        if name is not None:
            names.add(name)
    return names


def _function_name(statement):
    """Return the name directly before the first file-level "(", or None."""
    depth = 0
    for index, ch in enumerate(statement):
        if ch == "(":
            if depth == 0:
                prefix = statement[:index].rstrip()
                match = re.search(r"([A-Za-z_]\w*)$", prefix)
                if match is None:
                    return None
                name = match.group(1)
                before = prefix[: match.start()].strip()
                if not name.startswith(PREFIX) or not before:
                    return None
                return name
            depth += 1
        elif ch == ")":
            depth = max(0, depth - 1)
    return None


def exported_names(library, nm="nm"):
    """Return the set of rm_ names of type T defined in the static library."""
    result = subprocess.run(
        [nm, "-g", "--defined-only", library],
        capture_output=True,
        text=True,
        check=False,
    )
    if result.returncode != 0:
        raise RuntimeError("nm failed: " + result.stderr.strip())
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


def compare(exported, declared):
    """Return the list of difference lines; empty when the two sets are equal."""
    problems = []
    for name in sorted(exported - declared):
        problems.append("exported, not in the header: " + name)
    for name in sorted(declared - exported):
        problems.append("in the header, not exported: " + name)
    return problems


def main(argv):
    if len(argv) < 2:
        print("usage: check_c_exports.py <static library> <header> [<header> ...]", file=sys.stderr)
        return 1
    library, headers = argv[0], argv[1:]
    try:
        exported = exported_names(library)
    except FileNotFoundError:
        print("check_c_exports: nm is missing", file=sys.stderr)
        return 1
    except (RuntimeError, OSError) as error:
        print("check_c_exports: " + str(error), file=sys.stderr)
        return 1
    declared = set()
    for header in headers:
        try:
            with open(header, encoding="utf-8", errors="replace") as handle:
                declared |= declared_names(handle.read())
        except OSError as error:
            print("check_c_exports: " + str(error), file=sys.stderr)
            return 1
    if not exported:
        print("check_c_exports: no rm_ functions exported by " + library, file=sys.stderr)
        return 1
    if not declared:
        print("check_c_exports: no rm_ declarations in the headers", file=sys.stderr)
        return 1
    problems = compare(exported, declared)
    for problem in problems:
        print(problem)
    if problems:
        return 1
    print("check_c_exports: %d functions in the header and exported" % len(declared))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
