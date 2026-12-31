# ruff: noqa: ANN001, ANN201, D103, E501, PERF401, RUF005
"""Check the user pages of ricemath-cheb (standard library only). Use --self-test to test the check."""
import re
import sys
import tempfile
from pathlib import Path

B = "https://github.com/ricemath/ricemath-cheb/blob/main/"
LANGS = [("Rust", "README.md"), ("Go", "go/README.md"), ("Python", "python/README.md"),
         ("JavaScript and TypeScript", "wasm/js/README.md"), ("C", "docs/c-api.md"),
         ("R", "r/README.md"), ("Perl", "docs/perl.md"), ("Java", "java/README.md"),
         ("Ada", "docs/ada.md"), ("Kotlin", "kotlin/README.md"),
         ("Fortran", "fortran/README.md"), ("COBOL", "cobol/README.md"),
         ("MATLAB and Octave", "docs/matlab.md"),
         ("C# and .NET", "csharp/README.md"), ("Excel", "docs/excel.md"),
         ("PHP", "php/README.md"), ("Swift", "swift/README.md"),
         ("Visual Basic", "vb/README.md")]
LANGUAGES = "**Languages:** " + " | ".join(
    f"[{n}]({B + t})" for n, t in LANGS)
FOOTER = f"""---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence]({B}LICENSE-MIT) or the [Apache Licence 2.0]({B}LICENSE-APACHE), at your option.

<!-- user-page -->"""
MARK = "<!-- user-page -->"
PREP = "<!-- package: in preparation -->"
BANNED = ["factory-progress", "dev-0", "PLAN.md", "mutants", "lint standard", "fixture", "route O",
          "route X", "not yet published", "not published", "names no overlap"]
REGISTRY_ABSENCE = re.compile(
    r"\bnot\s+(?:yet\s+)?(?:on|in)\s+(?:the\s+)?"
    r"(?:nuget(?:\.org)?|maven\s+central|npm|cpan|pypi|crates\.io)\b",
    re.IGNORECASE,
)
PARTS = ["**In plain words:**", "**Inputs:**", "**Result:**", "**It fails when:**", "**Method:**"]
PAGES = ["README.md", "python/README.md", "wasm/js/README.md", "go/README.md", "r/README.md", "fortran/README.md", "cobol/README.md", "java/README.md", "csharp/README.md",
         "kotlin/README.md", "php/README.md", "swift/README.md", "vb/README.md"]
SPECIAL = ("functions.md", "under-construction.md")


def norm(s):
    return re.sub(r"[^a-z0-9]", "", s.lower())


def crate_functions(root):
    text = (root / "src/lib.rs").read_text(encoding="utf-8")
    # Generated forms follow their plain function in each language.
    generated = {
        name
        for path in (root / "src/generated").glob("*.rs")
        for name in re.findall(r"^pub fn (\w+)", path.read_text(encoding="utf-8"), re.MULTILINE)
    }
    names = []
    for m in re.finditer(r"pub use (\w+)::(?:\{([^}]*)\}|(\w+));", text):
        if m.group(1) in ("error", "float", "interval"):
            continue
        for n in (m.group(2) or m.group(3)).replace("\n", " ").split(","):
            if n.strip() and n.strip()[0].islower() and n.strip() not in generated:
                names.append(n.strip())
    return names


def sections(text):
    """Map the normalised name of each ### header to the text below it."""
    out, name, body = {}, None, []
    for line in text.splitlines() + ["# end"]:
        if line.startswith("#"):
            if name is not None:
                out[name] = "\n".join(body)
            name, body = None, []
            if line.startswith("### "):
                name = norm(re.sub(r"\(.*", "", line[4:].replace("`", "")).split()[0] if line[4:].strip() else "")
        else:
            body.append(line)
    return out


def plain(body):
    m = re.search(r"\*\*In plain words:\*\*\s*(.*?)(?=\n\s*\n|\n\*\*|\Z)", body, re.DOTALL)
    return " ".join(m.group(1).split()) if m else ""


def find(secs, fn):
    n = norm(fn)
    return secs.get(n) if n in secs else secs.get("new" + n)


def check_functions(root, funcs):
    path = root / "docs/pages/functions.md"
    if not path.is_file():
        return ["docs/pages/functions.md: the file is missing"]
    secs = sections(path.read_text(encoding="utf-8"))
    bad = []
    for fn in funcs:
        body = secs.get(norm(fn))
        if body is None:
            bad.append(f"docs/pages/functions.md: no ### header for {fn}")
        elif not plain(body):
            bad.append(f"docs/pages/functions.md: {fn} has no In plain words paragraph")
        else:
            bad += [f"docs/pages/functions.md: {fn} lacks {p}" for p in PARTS if p not in body]
    return bad


def text_problems(rel, text):
    head, _, tail = text.partition("\n## Technical notes")
    bad = [f"{rel}: banned text '{b}'" for b in BANNED if b in head]
    if re.search(r"^## ", tail, re.MULTILINE):
        bad.append(f"{rel}: ## Technical notes must be the last ## section")
    return bad


def registry_text_problems(rel, text):
    """Reject registry availability claims in user pages; keep platform tables intact."""
    bad = []
    for lineno, line in enumerate(text.splitlines(), 1):
        if line.lstrip().startswith("|"):
            continue
        if REGISTRY_ABSENCE.search(line):
            bad.append(f"{rel}:{lineno}: package absence from a registry: {line.strip()}")
    return bad


def check_page(root, rel, funcs, ref):
    text = (root / rel).read_text(encoding="utf-8")
    if MARK not in text:
        return []
    bad, base = [], rel.rsplit("/", 1)[-1]
    if LANGUAGES not in text:
        bad.append(f"{rel}: the Languages line is missing or changed")
    if FOOTER not in text:
        bad.append(f"{rel}: the footer text is missing or changed")
    if base not in SPECIAL and not re.search(r"^## Release notes\s*$", text, re.MULTILINE):
        bad.append(f"{rel}: the ## Release notes section is missing")
    bad += text_problems(rel, text)
    if base in SPECIAL or PREP in text:
        return bad
    secs = sections(text)
    skip = {norm(n).removeprefix("new") if norm(n) not in map(norm, funcs) else norm(n)
            for m in re.finditer(r"^Not in this language:\s*(.*)$", text, re.MULTILINE) for n in m.group(1).split(",")}
    # functions that only the Rust crate has so far (docs/pages/functions.md: "Rust only: ...")
    fpath = root / "docs/pages/functions.md"
    rust_only = fpath.read_text(encoding="utf-8") if fpath.is_file() else ""
    skip |= {norm(n) for m in re.finditer(r"^Rust only:\s*(.*)$", rust_only, re.MULTILINE)
             for n in m.group(1).split(",")}
    for fn in funcs:
        body = find(secs, fn)
        if body is None:
            if norm(fn) not in skip:
                bad.append(f"{rel}: no section for {fn} and no Not in this language line names it")
        elif ref[fn] not in " ".join(body.split()):
            bad.append(f"{rel}: the In plain words text of {fn} differs from functions.md")
    return bad


def run(root):
    funcs = crate_functions(root)
    bad = check_functions(root, funcs)
    ref = {}
    fpath = root / "docs/pages/functions.md"
    if fpath.is_file():
        secs = sections(fpath.read_text(encoding="utf-8"))
        ref = {f: plain(secs.get(norm(f), "")) for f in funcs}
    files = PAGES + ["perl/README.md"] + sorted(
        str(p.relative_to(root))
        for folder in ("docs", "docs/pages", "docs/guide", "docs/validation")
        for p in (root / folder).glob("**/*.md" if folder != "docs" else "*.md")
    )
    for rel in dict.fromkeys(files):
        path = root / rel
        if path.is_file():
            text = path.read_text(encoding="utf-8")
            bad += registry_text_problems(rel, text)
            bad += check_page(root, rel, funcs, ref)
    return bad


def self_test():
    fx = ("### rafter_length\n**In plain words:** Tells the length.\n**Inputs:** a\n**Result:** b\n"
          "**It fails when:** c\n**Method:** d\n")
    page = f"# T\n\n{LANGUAGES}\n\n### RafterLength\n**In plain words:** Tells the length.\n\n## Release notes\n\nx\n\n{FOOTER}\n"
    cases = {"good": (fx, page, True),
             "missing section": (fx, page.replace("### RafterLength", "### Other"), False),
             "changed words": (fx, page.replace("Tells the", "Gives the"), False),
             "no footer": (fx, page.replace("justanyone.com", "x.com"), False),
             "banned text": (fx, page.replace("x\n", "see PLAN.md\n", 1), False),
             "registry absence": (fx, page.replace("x\n", "The package is not on NuGet yet.\n", 1), False),
             "no languages": (fx, page.replace("Languages", "Tongues"), False),
             "no release notes": (fx, page.replace("## Release notes", "## Other"), False),
             "not-line": (fx, page.replace("### RafterLength", "### Zed") + "\nNot in this language: rafterLength\n", True),
             "technical notes": (fx, page.replace(FOOTER, FOOTER + "\n\n## Technical notes\n\nfixture\n"), True),
             "in preparation": (fx, page.replace("### RafterLength", "### Zed").replace("# T\n", "# T\n\n" + PREP + "\n", 1), True),
             "language page, no marker, no function": (fx, page.replace("### RafterLength", "### Zed"), False),
             "function part missing": (fx.replace("**Method:** d\n", ""), page, False)}
    for name, (f, p, ok) in cases.items():
        with tempfile.TemporaryDirectory() as d:
            root = Path(d)
            (root / "src").mkdir()
            (root / "docs/pages").mkdir(parents=True)
            (root / "src/lib.rs").write_text("pub use a::{rafter_length, Foo};\n", encoding="utf-8")
            (root / "docs/pages/functions.md").write_text(f, encoding="utf-8")
            (root / "go").mkdir()
            (root / "go/README.md").write_text(p, encoding="utf-8")
            got = run(root)
            if bool(got) == ok:
                print(f"self-test FAILED: {name}: {got}")
                return 1
    hit = registry_text_problems("go/README.md", "The package is not on NuGet yet.")
    if len(hit) != 1 or not hit[0].startswith("go/README.md:"):
        print(f"self-test FAILED: registry absence did not name page: {hit}")
        return 1
    if registry_text_problems("python/README.md", "| Platform | wheel | not on PyPI yet |"):
        print("self-test FAILED: platform table row was rejected")
        return 1
    with tempfile.TemporaryDirectory() as d:
        root = Path(d)
        (root / "src/generated").mkdir(parents=True)
        (root / "src/lib.rs").write_text(
            "pub use a::{plain, plain_ratio, manual_ratio};\n", encoding="utf-8")
        (root / "src/generated/a.rs").write_text(
            "pub fn plain_ratio() {}\n", encoding="utf-8")
        if crate_functions(root) != ["plain", "manual_ratio"]:
            print("self-test FAILED: only generated declarations are excluded")
            return 1
    print("check_pages self-test ok")
    return 0


if __name__ == "__main__":
    if "--self-test" in sys.argv:
        sys.exit(self_test())
    problems = run(Path(__file__).resolve().parent.parent)
    for p in problems:
        print("check_pages:", p)
    print("check_pages: ok" if not problems else f"check_pages: {len(problems)} fault(s)")
    sys.exit(1 if problems else 0)
