"""Check and write the bibliography of the public functions (standard library only).

Run `python3 -I tools/bibliography.py --check` to find a gap in the register, or
`--write` to make the generated files (works.bib, docs/pages/bibliography.md, the
`# References` part of each rustdoc, the Sources line in docs/pages/functions.md and one
README line). The form of the register is in docs/bibliography/README.md.
"""

from __future__ import annotations

import re
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
MODULES = [
    "adaptive",
    "algebra",
    "barycentric",
    "calculus",
    "clenshaw",
    "construct",
    "eigen",
    "interval",
    "points",
    "remez",
    "roots",
    "transform",
    "uncertainty",
]
KINDS = {
    "published",
    "textbook",
    "derived",
    "definition",
    "algorithm",
    "constants",
    "same-as",
}
READS = {"direct": 2, "via": 1, "none": 0}
ROLES = {"formula", "algorithm", "constants", "range", "see-also"}
BIB = "docs/bibliography"
PUB_FN = re.compile(r"^(\s*)pub (?:const )?fn (\w+)")
IMPL = re.compile(r"^impl(?:<[^>]*>)?\s+(\w+)")
SOURCES_RE = re.compile(r"^\*\*Sources:\*\*")


def scan_src(root: Path) -> dict[str, tuple[str, int]]:
    """Return name -> (file, line index) for each public function of the modules."""
    found: dict[str, tuple[str, int]] = {}
    for mod in MODULES:
        rel = f"src/{mod}.rs"
        path = root / rel
        if not path.is_file():
            continue
        owner = None
        for i, line in enumerate(path.read_text(encoding="utf-8").split("\n")):
            if line.startswith("}"):
                owner = None
            elif line.startswith("impl"):
                m = IMPL.match(line)
                owner = None if " for " in line or not m else m.group(1)
            m = PUB_FN.match(line)
            if m and (m.group(1) == "" or (owner and m.group(1) == "    ")):
                name = f"{owner}::{m.group(2)}" if m.group(1) else m.group(2)
                found[name] = (rel, i)
    return found


def load(root: Path):
    """Read the register files; return works, functions, gaps, first gaps."""
    base = root / BIB
    works = tomllib.loads((base / "works.toml").read_text(encoding="utf-8"))
    funcs = tomllib.loads((base / "functions.toml").read_text(encoding="utf-8"))

    def table(path: Path) -> dict[str, str]:
        out: dict[str, str] = {}
        if path.is_file():
            for row in path.read_text(encoding="utf-8").splitlines():
                if row.strip():
                    name, _, reason = row.partition("\t")
                    out[name.strip()] = reason.strip()
        return out

    gaps = table(root / "docs/missing-citations.txt")
    first = set(table(base / "first-gaps.txt"))
    return works, funcs, gaps, first


def heading_slug(title: str) -> str:
    """Make the anchor of a Markdown heading."""
    text = re.sub(r"[^\w\- ]", "", title.strip().lower())
    return text.replace(" ", "-")


def has_heading(root: Path, method: str) -> bool:
    """Tell whether `docs/methods/<module>.md#<heading>` exists."""
    path, _, anchor = method.partition("#")
    file = root / path
    if not file.is_file() or not anchor:
        return False
    for line in file.read_text(encoding="utf-8").splitlines():
        m = re.match(r"^#+\s+(.*)$", line)
        if m and heading_slug(m.group(1)) == anchor:
            return True
    return False


def entry_for(funcs: dict, name: str):
    """Return the entry of a function, or its `Type::*` entry."""
    if name in funcs:
        return funcs[name]
    if "::" in name and f"{name.split('::')[0]}::*" in funcs:
        return funcs[f"{name.split('::')[0]}::*"]
    return None


def complete(funcs: dict, name: str, seen=()) -> bool:
    """Tell whether a function is complete (rules of docs/bibliography/README.md)."""
    e = entry_for(funcs, name)
    if e is None or name in seen:
        return False
    kind = e.get("kind")
    if kind == "same-as":
        return complete(funcs, e.get("of", ""), seen + (name,))
    if kind in ("definition", "derived"):
        return True
    return any(
        r.get("read") in ("direct", "via") and r.get("locator", "missing") != "missing"
        for r in e.get("refs", [])
    )


def check_register(root: Path, src, works, funcs, gaps, first) -> list[str]:
    """Return the problems of the register."""
    bad: list[str] = []
    for name in src:
        if entry_for(funcs, name) is None and name not in gaps:
            bad.append(
                f"{name}: no entry in functions.toml and not in the gap list; add an entry"
            )
    for name, e in funcs.items():
        covered = name in src or (
            name.endswith("::*") and any(s.startswith(name[:-1]) for s in src)
        )
        if not covered:
            bad.append(f"{name}: no such public function in src/; remove the entry")
            continue
        kind = e.get("kind")
        if kind not in KINDS:
            bad.append(f"{name}: kind must be one of {sorted(KINDS)}")
        if kind == "same-as":
            if e.get("of") not in src:
                bad.append(f"{name}: same-as needs `of` = a public function")
        elif not has_heading(root, e.get("method", "")):
            bad.append(
                f"{name}: write a section for it; method = docs/methods/<module>.md#<heading> is missing"
            )
        for r in e.get("refs", []):
            if r.get("work") not in works:
                bad.append(
                    f"{name}: ref names no work: {r.get('work')!r}; add it to works.toml"
                )
            if r.get("read") not in READS:
                bad.append(
                    f"{name}: ref of {r.get('work')}: read must be direct, via or none"
                )
            if r.get("role", "formula") not in ROLES:
                bad.append(
                    f"{name}: ref of {r.get('work')}: role must be one of {sorted(ROLES)}"
                )
            if r.get("read") == "via" and r.get("via") not in works:
                bad.append(
                    f"{name}: ref of {r.get('work')}: read via needs `via` = the key of a work"
                )
            if r.get("read") in ("direct", "via") and r.get("locator", "missing") in (
                "",
                "missing",
            ):
                bad.append(
                    f"{name}: ref of {r.get('work')}: a direct or via ref needs a locator"
                )
    for name in src:
        done = complete(funcs, name)
        if done and name in gaps:
            bad.append(
                f"{name}: complete but in docs/missing-citations.txt; remove the line"
            )
        if not done and entry_for(funcs, name) is not None and name not in gaps:
            bad.append(
                f"{name}: not complete; add `{name}<TAB>reason` to docs/missing-citations.txt"
            )
    for name in gaps:
        if name not in first:
            bad.append(
                f"{name}: gap name is not in first-gaps.txt (the list only gets shorter)"
            )
        if name not in src:
            bad.append(f"{name}: gap name is not a public function in src/")
    return bad


def check_specs(root: Path, works, funcs) -> list[str]:
    """A spec citation with `work: <key>` may not say more than the register."""
    top: dict[str, int] = {}
    for e in funcs.values():
        for r in e.get("refs", []):
            top[r["work"]] = max(top.get(r["work"], 0), READS.get(r.get("read"), 0))
    bad: list[str] = []
    for spec in sorted((root / "spec").glob("*.yaml")):
        blocks = re.split(
            r"^\s*- source:", spec.read_text(encoding="utf-8"), flags=re.MULTILINE
        )[1:]
        for block in blocks:
            w = re.search(r"^\s+work:\s*(\S+)", block, re.MULTILINE)
            r = re.search(r"^\s+read:\s*(\w+)", block, re.MULTILINE)
            if not w:
                continue
            key = w.group(1)
            if key not in works:
                bad.append(f"{spec.name}: citation work {key!r} is not in works.toml")
            elif r and READS.get(r.group(1), 0) > top.get(key, 0):
                bad.append(
                    f"{spec.name}: read {r.group(1)} for {key} says more than the register"
                )
    return bad


def short_cite(w: dict) -> str:
    """Make a short plain citation of a work."""
    names = [a.split(",")[0] for a in w.get("authors", [])]
    who = (
        names[0]
        if len(names) == 1
        else " and ".join(names[:2])
        if len(names) == 2
        else f"{names[0]} and others"
    )
    return f"{who} ({w.get('year')}), {w.get('title')}"


def read_words(level: int | None) -> str:
    """Say a read state in plain words."""
    return {
        2: "read by the authors of the spec",
        1: "taken from another source that was read",
        0: "not read by anybody here; the page and equation are not known",
    }.get(level, "not used")


def refs_lines(name: str, e: dict, works: dict) -> list[str]:
    """Make the lines of the `# References` part of one function."""
    if e.get("kind") == "same-as":
        return [f"- Same method as `{e['of']}`."]
    out = [f"- Method: {e['method']}"]
    for r in e.get("refs", []):
        via = f", via {r['via']}" if r.get("read") == "via" else ""
        out.append(
            f"- {short_cite(works[r['work']])}; locator: {r.get('locator', 'missing')}; read: {r['read']}{via}."
        )
    return out


def render(root: Path, src, works, funcs, gaps) -> dict[str, str]:
    """Return path -> new text for every generated file."""
    out: dict[str, str] = {}
    users: dict[str, list[str]] = {k: [] for k in works}
    level: dict[str, int] = {}
    for n, e in funcs.items():
        for r in e.get("refs", []):
            users.setdefault(r["work"], []).append(n)
            level[r["work"]] = max(level.get(r["work"], 0), READS.get(r["read"], 0))
    bib = []
    for k, w in works.items():
        typ = {"paper": "article", "book": "book", "report": "techreport"}.get(
            w["kind"], "misc"
        )
        fields = [
            ("author", " and ".join(w.get("authors", []))),
            ("title", w["title"]),
            ("year", w["year"]),
            (
                "journal" if typ == "article" else "publisher",
                w.get("container") or w.get("publisher"),
            ),
            ("volume", w.get("volume")),
            ("number", w.get("issue")),
            ("pages", w.get("pages")),
            ("doi", w.get("doi")),
            ("url", w.get("url")),
        ]
        body = ",\n".join(f"  {a} = {{{b}}}" for a, b in fields if b)
        bib.append(f"@{typ}{{{k},\n{body}\n}}\n")
    out[f"{BIB}/works.bib"] = "\n".join(bib)
    intro = (
        "Each work below is a source of a method in this library. A work that nobody read stays visible "
        "here until the gap is closed. The data come from `docs/bibliography/works.toml`; do not edit this "
        "page by hand."
    )
    page = ["# Bibliography", "", intro, ""]
    for k, w in works.items():
        page += [f"## {k}", "", f"{short_cite(w)}."]
        if w.get("container"):
            page.append(
                f"{w['container']} {w.get('volume', '')}({w.get('issue', '')}), {w.get('pages', '')}."
                if w.get("issue")
                else w["container"] + "."
            )
        if w.get("publisher"):
            page.append(f"{w['publisher']}.")
        if w.get("doi"):
            page.append(f"DOI: {w['doi']}.")
        page += [
            "",
            f"- Publication data checked: {w.get('checked', 'no')}.",
            f"- Read state: {read_words(level.get(k)) if users.get(k) else 'not used by a function'}.",
            "- Functions: "
            + (", ".join(f"`{n}`" for n in sorted(set(users[k]))) or "none")
            + ".",
            "",
        ]
    out["docs/pages/bibliography.md"] = "\n".join(page)
    mods: dict[str, list[tuple[str, int]]] = {}
    for n, (f, i) in src.items():
        mods.setdefault(f, []).append((n, i))
    for f, items in mods.items():
        lines = (root / f).read_text(encoding="utf-8").split("\n")
        for n, i in sorted(items, key=lambda t: -t[1]):
            e = entry_for(funcs, n)
            if e is None:
                continue
            indent = re.match(r"\s*", lines[i]).group(0)
            j = i - 1
            while j >= 0 and lines[j].strip().startswith("#["):
                j -= 1
            k = j
            while k >= 0 and lines[k].strip().startswith("///"):
                k -= 1
            doc = list(range(k + 1, j + 1))
            at = [x for x in doc if lines[x].strip() == "/// # References"]
            if at:
                del lines[at[0] - 1 : j + 1]
                j = at[0] - 2
            block = [f"{indent}///", f"{indent}/// # References", f"{indent}///"]
            block += [f"{indent}/// {t}" for t in refs_lines(n, e, works)]
            lines[j + 1 : j + 1] = block
        out[f] = "\n".join(lines)
    fp = root / "docs/pages/functions.md"
    if fp.is_file():
        lines = fp.read_text(encoding="utf-8").split("\n")
        new: list[str] = []
        cur = None
        for line in lines:
            if SOURCES_RE.match(line):
                continue
            new.append(line)
            m = re.match(r"^### (\S+)$", line)
            if m:
                cur = m.group(1)
            if line.startswith("**Method:**") and cur:
                e = entry_for(funcs, cur)
                if e is not None:
                    state = (
                        "complete"
                        if complete(funcs, cur)
                        else "a gap: " + gaps.get(cur, "not complete")
                    )
                    ws = (
                        ", ".join(sorted({r["work"] for r in e.get("refs", [])}))
                        or "none"
                    )
                    new.append(
                        f"**Sources:** {ws}; status: {state}. See [the bibliography](bibliography.md).  "
                    )
        out["docs/pages/functions.md"] = "\n".join(new)
    total = len(src)
    done = sum(1 for n in src if complete(funcs, n))
    rm = (root / "README.md").read_text(encoding="utf-8").split("\n")
    while any(x.startswith("**Sources and methods:**") for x in rm):
        at = next(
            i for i, x in enumerate(rm) if x.startswith("**Sources and methods:**")
        )
        del rm[at : at + 2]
    base = "https://github.com/ricemath/ricemath-cheb/blob/main/"
    note = (
        f"**Sources and methods:** {done} of {total} functions in the checked part have a complete "
        f"source or derivation; the others are in [the gap list]({base}docs/missing-citations.txt). "
        f"See [the bibliography]({base}docs/pages/bibliography.md)."
    )
    head = next((i for i, x in enumerate(rm) if x.strip() == "## Sources"), None)
    if head is not None:
        rm[head + 1 : head + 1] = ["", note]
    out["README.md"] = "\n".join(rm)
    return out


def run(root: Path, write: bool) -> list[str]:
    """Check (or write) and return the problems."""
    src = scan_src(root)
    works, funcs, gaps, first = load(root)
    bad = check_register(root, src, works, funcs, gaps, first) + check_specs(
        root, works, funcs
    )
    if bad:
        return bad
    for rel, text in render(root, src, works, funcs, gaps).items():
        p = root / rel
        old = p.read_text(encoding="utf-8") if p.is_file() else None
        if old != text:
            if write:
                p.parent.mkdir(parents=True, exist_ok=True)
                p.write_text(text, encoding="utf-8")
            else:
                bad.append(
                    f"{rel}: differs from the output of --write; run tools/bibliography.py --write"
                )
    return bad


def main(argv: list[str]) -> int:
    """Run the command line."""
    root = ROOT
    if "--root" in argv:
        root = Path(argv[argv.index("--root") + 1]).resolve()
    if "--check" not in argv and "--write" not in argv:
        print(
            "usage: bibliography.py (--check | --write) [--root DIR]", file=sys.stderr
        )
        return 2
    bad = run(root, "--write" in argv)
    for line in bad:
        print(f"bibliography: {line}", file=sys.stderr)
    if not bad:
        print("bibliography: ok")
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
