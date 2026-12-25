"""Fail when a tracked file is a scratch, build or object file.

Run from the repository root with `python3 -I tools/scratch/check_scratch_files.py`.
  --self-test       check the matcher on known paths, no repository needed
  --paths P [P ...] check the given paths instead of the repository file list
Without arguments it lists `git ls-files`; in a copy without git it walks the
files and leaves out `target/`.
"""

import fnmatch
import os
import shutil
import subprocess
import sys
from pathlib import Path

# Whole paths or path prefixes that must never be tracked.
BAD_PREFIXES = ("tmp-cpan/", "perl/blib/", "python/build/")
BAD_PATHS = ("perl/pm_to_blib",)
BAD_GLOBS = ("perl/MYMETA.*", ".grok-write-*", "*.orig", "*.tmp")
# Directory names that must never be tracked (a `.scratch*` folder or any `obj` folder).
BAD_DIR_GLOBS = (".scratch*", "obj")
BAD_EXTENSIONS = (".o", ".so", ".a", ".dll", ".exe", ".class", ".pyc")


def is_scratch(path: str) -> bool:
    """Return True when the repository path is a scratch, build or object file."""
    parts = path.split("/")
    name = parts[-1]
    if path.startswith(BAD_PREFIXES) or path in BAD_PATHS:
        return True
    if any(fnmatch.fnmatchcase(path, glob) for glob in BAD_GLOBS):
        return True
    if any(fnmatch.fnmatchcase(name, glob) for glob in BAD_GLOBS):
        return True
    if any(fnmatch.fnmatchcase(part, glob) for part in parts[:-1] for glob in BAD_DIR_GLOBS):
        return True
    return name.endswith(BAD_EXTENSIONS)


def repository_files(root: str = ".") -> list[str]:
    """Return the file list: git's index when there is a .git, else a walk without target/."""
    if (Path(root) / ".git").exists():
        git = shutil.which("git")
        if git is None:
            message = "scratch files: git not found on PATH"
            raise SystemExit(message)
        # Only the fixed git tool runs, by its resolved path. The root stays a separate argument.
        options = {
            "args": [git, "-C", root, "ls-files", "-z"],
            "capture_output": True,
        }
        result = subprocess.run(check=False, **options)
        if result.returncode != 0:
            raise SystemExit("scratch files: git ls-files failed: " + result.stderr.decode())
        return [p for p in result.stdout.decode("utf-8", "surrogateescape").split("\0") if p]
    files = []
    for dirpath, dirnames, filenames in os.walk(root):
        dirnames[:] = [d for d in dirnames if d not in (".git", "target")]
        files.extend((Path(dirpath) / name).relative_to(root).as_posix() for name in filenames)
    return files


def self_test() -> None:
    """Check the matcher on paths that must match and paths that must not."""
    must_match = [
        "tmp-cpan/x/perl/Makefile",
        "perl/blib/lib/Math/RiceMath/Cheb.pm",
        "perl/pm_to_blib",
        "perl/MYMETA.json",
        "python/build/lib/x.py",
        "src/notes.orig",
        "docs/draft.tmp",
        "tools/.grok-write-1234",
        "work/.scratch-2/a.txt",
        "csharp/src/obj/Debug/x.dll",
        "bin/tool.exe",
        "capi/libfoo.a",
        "build/x.pyc",
        "wasm/js/cheb.o",
        "java/Foo.class",
        "lib/libx.so",
    ]
    must_pass = [
        "src/lib.rs",
        "perl/lib/Math/RiceMath/Cheb.pm",
        "perl/lib/MYMETA.pm",
        "docs/objects.md",
        "tools/scratch/check_scratch_files.py",
        "tmp-cpanel.txt",
        "python/src/pyrmath/__init__.py",
        "wasm/js/cheb.wasm",
    ]
    wrong = [p for p in must_match if not is_scratch(p)]
    wrong += [p for p in must_pass if is_scratch(p)]
    if wrong:
        raise SystemExit("scratch files: self-test failed for " + ", ".join(wrong))


def main(argv: list[str]) -> int:
    """Run the self-test or check the paths, and return the exit status."""
    if argv[:1] == ["--self-test"]:
        self_test()
        print("scratch files: self-test passed")
        return 0
    paths = argv[1:] if argv[:1] == ["--paths"] else repository_files()
    bad = sorted(p for p in paths if is_scratch(p))
    if bad:
        for path in bad:
            print("scratch files: tracked scratch or build file: " + path, file=sys.stderr)
        raise SystemExit(1)
    print(f"scratch files: none of {len(paths)} tracked files is a scratch or build file")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
