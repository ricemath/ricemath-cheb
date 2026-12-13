import json
import pathlib
import re
import sys

G = pathlib.Path("docs/worker-notes/gen")
B = "https://github.com/ricemath/ricemath-cheb/blob/main/"
exec((G / "examples.py").read_text())
fm = pathlib.Path("docs/pages/functions.md").read_text()
intro = re.search(r"## In plain words\n\n(.*?)\n\n## Words", fm, re.S).group(1)


def sec(fn):
    return re.search(r"### %s\n(.*?)(?=\n###|\n## |\n---)" % fn, fm, re.S).group(1)


def plainw(fn):
    return " ".join(re.search(r"\*\*In plain words:\*\*\s*(.*?)\s*\n\*\*Inputs", sec(fn), re.S).group(1).split())


def methodw(fn):
    return " ".join(re.search(r"\*\*Method:\*\*\s*(.*)", sec(fn)).group(1).split())


dump = "dump" in sys.argv
out = [(G / "test_head.rs").read_text()]
for n in NAMES:
    body = "\n".join(("    " + l) if l else "" for l in EX[n].splitlines())
    out.append(f"\nfn example_{n}() -> Result<(), Box<dyn core::error::Error>> {{\n{body}\n    Ok(())\n}}\n")
out.append("\nconst EXAMPLES: [(&str, Example); %d] = [\n" % len(NAMES))
out += [f'    ("{n}", example_{n}),\n' for n in NAMES]
out.append("];\n")
if dump:
    out.append("""
#[test]
fn dump_outputs() -> TestResult {
    let mut text = String::from("{");
    for (name, run) in EXAMPLES {
        OUT.with(|out| out.borrow_mut().clear());
        run()?;
        let got = OUT.with(|out| out.borrow().clone());
        text.push_str(&format!("{:?}: {:?},", name, got));
    }
    text.push_str("\\"end\\": \\"\\"}");
    std::fs::write("docs/worker-notes/gen/outputs.json", text)?;
    Ok(())
}
""")
out.append((G / "test_tail.rs").read_text())
pathlib.Path("tests/readme_for_users.rs").write_text("".join(out))

p = G / "outputs.json"
outputs = json.loads(p.read_text()) if p.exists() else {}


def exblock(n, main=False):
    b = EX[n]
    if main:
        b = ("fn main() -> Result<(), Box<dyn core::error::Error>> {\n"
             + "\n".join(("    " + l) if l else "" for l in b.splitlines()) + "\n    Ok(())\n}")
    return ("```rust\n" + b + "\n```\n\nPrinted result:\n\n```text\n" + outputs.get(n, "").rstrip("\n") + "\n```\n")


exec((G / "readme_data.py").read_text())
pathlib.Path("README.md").write_text(README_TEXT)
