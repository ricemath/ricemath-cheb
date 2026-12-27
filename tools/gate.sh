#!/usr/bin/env bash
# The gate: every check of the repository. Run from anywhere: nice -n 10 tools/gate.sh
# Offline on purpose: nothing here may reach the network. The last line of a green run is
# "GATE GREEN".
set -euo pipefail
JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"
export PATH="$JS_TOOLS/node_modules/.bin:$HOME/.local/bin:$HOME/.cargo/bin:$PATH:$HOME/.local/go/bin:$HOME/go/bin:$HOME/perl5/bin:$HOME/.local/rlang/bin"
export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
# AUnit (aunit.gpr) lives in these folders on the usual installs; keep the present value.
export GPR_PROJECT_PATH="${GPR_PROJECT_PATH:+$GPR_PROJECT_PATH:}/usr/share/gpr:/usr/local/share/gpr:$HOME/.local/share/gpr"
cd "$(dirname "$0")/.."
export CARGO_NET_OFFLINE=true
export RICEMATH_REPO_TESTS=1
export XDG_CACHE_HOME="${XDG_CACHE_HOME:-$PWD/target/cache}"
J="-j 2"

fail() { printf 'gate: ERROR: %s\n' "$*" >&2; exit 1; }
require_tool() { command -v "$1" >/dev/null 2>&1 || fail "required tool $1 is not installed"; }
require_target() {
  local installed
  installed=$(rustup target list --installed) || fail "cannot list installed Rust targets"
  case $'\n'"$installed"$'\n' in
    *$'\n'"$1"$'\n'*) ;;
    *) fail "required Rust target $1 is not installed (rustup target add $1)" ;;
  esac
}

for tool in c++ cargo cc clang-tidy java javac javadoc cobc cppcheck dotnet g++ gcc go gofumpt goimports golangci-lint mh_lint mh_metric mh_style mkoctfile node octave perl perlcritic perltidy prove R Rscript ruff rustup staticcheck tsc wine gfortran fpm x86_64-w64-mingw32-gcc; do
  require_tool "$tool"
done
for target in thumbv7em-none-eabihf wasm32-unknown-unknown x86_64-pc-windows-gnu; do
  require_target "$target"
done
perl -MFFI::Platypus -e1 >/dev/null 2>&1 || fail "required Perl module FFI::Platypus is missing"
perl -MTest2::V0 -e1 >/dev/null 2>&1 || fail "required Perl module Test2::V0 is missing"
require_tool eslint
require_tool prettier
[ -d "$JS_TOOLS/node_modules/@types/node" ] || fail "required JavaScript package @types/node is not installed"
[ -d "$JS_TOOLS/node_modules/typescript-eslint" ] || fail "required JavaScript package typescript-eslint is not installed"
cargo fmt --version >/dev/null 2>&1 || fail "required Rust component rustfmt is not installed"
cargo clippy --version >/dev/null 2>&1 || fail "required Rust component clippy is not installed"

step() { printf '\n== %s\n' "$*"; }

step "third-party licence texts: NOTICE is current (tools/third_party_notices.py)"
python3 -I tools/third_party_notices.py --check
for copy in wasm/build-npm.sh wasm/js/package.json .github/workflows/c-release.yml; do
  grep -q NOTICE "$copy" || fail "$copy does not carry NOTICE"
done

step "gate prerequisite regression tests"
node --test .github/workflows/gate-prerequisites.mjs

step "no tracked scratch, build or object file (tools/scratch/check_scratch_files.py)"
python3 -I tools/scratch/check_scratch_files.py --self-test
python3 -I tools/scratch/check_scratch_files.py

step "workflow actions are pinned by full commit hash"
node .github/workflows/gate-prerequisites.mjs --check-workflows .github/workflows

step "PyPI publish job in wheels.yml"
node .github/workflows/gate-prerequisites.mjs --check-wheels .github/workflows/wheels.yml

step "workflow action pins: no known-bad pypi pin, every uses: ref is a full commit sha"
python3 -I tools/check_action_pins.py
python3 -I tools/check_action_pins.py --self-test

step "npm workflow: manual runs dry-run only, publish only on an npm-v tag from environment npm"
python3 -I tools/check_npm_workflow.py --self-test
python3 -I tools/check_npm_workflow.py .github/workflows/npm.yml

step "Python package version equals the crate version"
python3 -I tools/check_versions.py
python3 -I tools/check_versions.py --self-test

step "user pages: plain words, footer and Languages line"
python3 -I tools/check_pages.py --self-test
python3 -I tools/check_pages.py

step "release files: CITATION.cff and .zenodo.json"
python3 -I - <<'PY'
import json
import re
from pathlib import Path


def require(condition, message):
    if not condition:
        raise SystemExit("release files: " + message)


# Read the scalar fields used by the seed CFF form, without a YAML dependency.
citation = Path("CITATION.cff").read_text(encoding="utf-8")
fields = {}
for line in citation.splitlines():
    match = re.fullmatch(r"(?:\s*-\s*)?\s*([\w-]+):\s*(.*?)\s*", line)
    if match:
        key, value = match.groups()
        fields.setdefault(key, []).append(value)

require(fields.get("cff-version") == ["1.2.0"], "CFF version must be 1.2.0")
require(fields.get("license") == ['"MIT OR Apache-2.0"'], "CFF license must be MIT OR Apache-2.0")
for key in ("orcid", "doi", "date-released"):
    require(all(value == '""' for value in fields.get(key, [])), "CFF " + key + " must be empty")
titles = fields.get("title", [])
require(len(titles) == 1, "CFF must have one title")
title = titles[0]
if title.startswith('"'):
    title = json.loads(title)
elif title.startswith("'") and title.endswith("'"):
    title = title[1:-1].replace("''", "'")
require(bool(title), "CFF title must not be empty")

zenodo = json.loads(Path(".zenodo.json").read_text(encoding="utf-8"))
require(isinstance(zenodo, dict), "Zenodo metadata must be an object")
require(zenodo.get("title") == title, "titles must match")
require(zenodo.get("license") == "MIT OR Apache-2.0", "Zenodo license must be MIT OR Apache-2.0")
for key in ("doi", "publication_date"):
    require(zenodo.get(key) == "", "Zenodo " + key + " must be empty")
creators = zenodo.get("creators")
require(isinstance(creators, list) and bool(creators), "Zenodo must have creators")
for creator in creators:
    require(isinstance(creator, dict) and creator.get("orcid") == "", "creator orcid must be empty")
PY

step "crates.io package: file list and size"
python3 -I - <<'PY'
import os
import subprocess
import tarfile
import tempfile
from pathlib import Path

# Files outside src/, tests/ and examples/ that a test under tests/ reads (Cargo.toml `include`).
EXTRA = (
    "docs/guide/add-and-multiply-series.md", "docs/guide/approximate-function-adaptive.md",
    "docs/guide/barycentric-interpolation.md", "docs/guide/chebyshev-coefficients-from-values.md",
    "docs/guide/chebyshev-points.md", "docs/guide/derivative-and-integral-of-series.md",
    "docs/guide/evaluate-chebyshev-series-clenshaw.md", "docs/guide/index.md",
    "docs/guide/real-roots-of-series.md", "docs/c-api.md", "docs/excel-xll.md", "docs/go.md",
    "docs/matlab.md", "docs/perl.md", "docs/python.md", "docs/wasm.md", "docs/sverif/report.md",
    "docs/sverif/dod.md", "docs/sverif/followups.md", "docs/mutants/5-eigen-float.md",
    "docs/mutants/6-float-algebra.md", "docs/validation-report.json", "tools/lint/baseline.txt",
    "tools/lint/check_fn_docs.py", "tools/lint/check_lints.py", "tools/lint/ruff.toml",
    "tools/lint/ruff-baseline.toml", "tools/oracle/gen_fixtures.py", "tools/oracle/funcs.py",
    "tools/oracle/README.md", "tools/check_fixtures.py", "tools/check_specs.py", "PLAN.md",
    "spec/algebra.yaml", "spec/barycentric.yaml", "spec/calculus.yaml",
    "spec/chebyshev_points.yaml", "spec/eval_series.yaml", "spec/from_fn_adaptive.yaml",
    "spec/from_fn.yaml", "spec/hessenberg_eigenvalues.yaml", "spec/roots.yaml",
    "spec/transform.yaml",
)
ALLOWED = {
    "Cargo.toml", "Cargo.toml.orig", "Cargo.lock", ".cargo_vcs_info.json", "README.md",
    "LICENSE-MIT", "LICENSE-APACHE", "NOTICE", "PROVENANCE.md", "CHANGELOG.md", "CITATION.cff",
    *EXTRA,
}
REQUIRED = ("Cargo.toml", "README.md", "LICENSE-MIT", "LICENSE-APACHE", "src/lib.rs")
LIMIT = 5_000_000

result = subprocess.run(
    ["cargo", "package", "--list", "--allow-dirty", "--offline"],
    capture_output=True, text=True, check=False,
)
if result.returncode != 0:
    raise SystemExit("crates.io package: cargo package --list failed:\n" + result.stderr)
paths = [line for line in result.stdout.splitlines() if line]
for path in paths:
    if path not in ALLOWED and not path.startswith(("src/", "tests/", "examples/")):
        raise SystemExit("crates.io package: path not allowed in the package: " + path)
for path in REQUIRED:
    if path not in paths:
        raise SystemExit("crates.io package: required path missing from the package: " + path)
handle, archive = tempfile.mkstemp(suffix=".tar.gz")
os.close(handle)
try:
    with tarfile.open(archive, "w:gz") as tar:
        for path in paths:
            if Path(path).is_file():
                tar.add(path)
    size = os.path.getsize(archive)
finally:
    os.remove(archive)
if size > LIMIT:
    raise SystemExit(f"crates.io package: archive is {size} bytes, more than {LIMIT}")
print(f"crates.io package: {len(paths)} files, archive {size} bytes")
PY

step "crates.io package: unpack it outside the repository and run its tests with no python3, node or git"
pkg_tmp="$(mktemp -d)"
cargo package --no-verify --allow-dirty --offline
pkg_files=(target/package/ricemath-cheb-*.crate)
{ [ "${#pkg_files[@]}" -eq 1 ] && [ -f "${pkg_files[0]}" ]; } || fail "expected exactly one ricemath-cheb .crate file in target/package"
pkg_bin="$pkg_tmp/bin"
mkdir -p "$pkg_bin" "$pkg_tmp/unpacked"
for tool in cargo rustc cc gcc ld as ar; do
  tool_path="$(command -v "$tool" || true)"
  if [ -n "$tool_path" ]; then ln -s "$tool_path" "$pkg_bin/$tool"; fi
done
for tool in python3 node git; do
  printf '#!/bin/sh\necho "%s is not available in the package test" >&2\nexit 127\n' "$tool" > "$pkg_bin/$tool"
  chmod +x "$pkg_bin/$tool"
done
tar -xzf "${pkg_files[0]}" -C "$pkg_tmp/unpacked"
pkg_out="$pkg_tmp/test.out"
pkg_status=0
pkg_target="$PWD/target/package-test"
# Cargo does not rebuild a test binary when only the folder of the package changes (env! paths), so drop the old build of the crate.
(cd "$pkg_tmp"/unpacked/ricemath-cheb-* && PATH="$pkg_bin" CARGO_TARGET_DIR="$pkg_target" cargo clean --offline -p ricemath-cheb \
  && PATH="$pkg_bin" CARGO_TARGET_DIR="$pkg_target" cargo test --offline) > "$pkg_out" 2>&1 || pkg_status=$?
if [ "$pkg_status" -ne 0 ]; then cat "$pkg_out"; fi
pkg_total=0
while IFS= read -r pkg_line; do
  if [[ "$pkg_line" =~ ^test\ result:\ ok\.\ ([0-9]+)\ passed ]]; then pkg_total=$((pkg_total + BASH_REMATCH[1])); fi
done < "$pkg_out"
echo "package tests passed: $pkg_total"
rm -r "$pkg_tmp"
[ "$pkg_status" -eq 0 ] || fail "the tests of the unpacked package failed"
[ "$pkg_total" -gt 0 ] || fail "the tests of the unpacked package ran 0 tests"

step "fixtures match tests/fixtures/MANIFEST (standard-library check)"
python3 -I tools/check_fixtures.py

step "each public routine is in a spec, each spec names a routine module (standard-library check)"
python3 -I tools/check_specs.py

step "public functions have Usage, Examples, See also, and Errors for Result"
python3 -I tools/lint/check_fn_docs.py

step "cargo fmt --check"
cargo fmt --all --check

step "cargo clippy -D warnings"
cargo clippy --offline --locked $J --workspace --all-targets -- -D warnings

step "lint standard v1"
python3 -I tools/lint/check_lints.py
python3 -I tools/lint/check_lints.py --self-test
step "C lint v1"
C_INC="-I capi/include"; C_HEADERS="capi/include/*.h"; C_FILES=$(find capi -name '*.c' 2>/dev/null | sort || true)
if [ -z "$C_FILES" ]; then echo "SKIPPED: no C files"
else
  W="-Wall -Wextra -Wpedantic -Werror"
  cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
  for f in $C_FILES; do gcc -std=c99 $W -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $C_INC -c "$f" -o /dev/null; done
  for h in $C_HEADERS; do echo "#include \"$h\"" | gcc -std=c11 $W -fsyntax-only -I . -x c -; echo "#include \"$h\"" | g++ -std=c++11 $W -fsyntax-only -I . -x c++ -; done
  if [ -f capi/tests/smoke.c ]; then gcc -std=c99 -g -fsanitize=address,undefined -fno-sanitize-recover=all $C_INC capi/tests/smoke.c target/release/lib*_capi.a -ldl -lpthread -lm -o target/release/lint-asan; target/release/lint-asan > /dev/null; fi
  clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet $C_FILES -- -std=c99 $C_INC
  cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $C_INC $C_FILES
fi
step "JavaScript lint v1"
JS_FILES=$(find wasm js tools \( -name '*.js' -o -name '*.mjs' \) 2>/dev/null | sort || true)
if [ -z "$JS_FILES" ]; then echo "SKIPPED: no JavaScript files"
else
  for f in $JS_FILES; do node --check "$f"; done
fi
if [ -n "$(find wasm/js -name '*.js' 2>/dev/null || true)" ]; then tsc -p tools/lint/tsconfig.lint.json; fi
step "Python: package name prefix is pyrmath"
a='py''rm'; b='PY''RM'
if [ -n "$(git grep -n -I -P "${a}(?!ath)|${b}(?!ATH)" -- . ':!.git-msg' ':!docs/planning/' || true)" ]; then
  echo "old Python name prefix: rename to pyrmath"; exit 1
fi
step "Python lint v1"
ruff check --config tools/lint/ruff-baseline.toml $(find tools tests -name '*.py' | sort)
step "shell lint v1"
for f in $(find tools -name '*.sh' | sort); do bash -n "$f"; done

step "cargo test"
cargo test --offline --locked $J --workspace

step "validation report matches docs/validation-report.json"
mkdir -p target
cargo run --offline --locked $J --example validation_report -- target/validation-report.json
cmp target/validation-report.json docs/validation-report.json

step "cargo test --no-default-features (no_std mode on the host)"
cargo test --offline --locked $J --no-default-features

step "cargo doc, warnings are errors"
RUSTDOCFLAGS="-D warnings" cargo doc --offline --locked $J --workspace --no-deps

step "no_std build for a microcontroller target (thumbv7em-none-eabihf)"
cargo build --offline --locked $J --no-default-features --target thumbv7em-none-eabihf

step "C library: release build"
cargo build --offline --locked $J --release -p ricemath-cheb-capi

step "C library: header equals exports"
python3 -I tools/check_c_exports.py target/release/libricemath_cheb_capi.a capi/include/ricemath_cheb.h
python3 -I tools/test_check_c_exports.py

step "Java: javac with all lint warnings as errors, plain test programs, javadoc with no warning (java/)"
mkdir -p target/java
JAVA_BUILD=$(mktemp -d target/java/check-XXXXXX)
mkdir -p "$JAVA_BUILD/classes" "$JAVA_BUILD/test"
javac -Xlint:all -Werror --release 22 -d "$JAVA_BUILD/classes" java/src/main/java/com/ricemath/cheb/*.java
javac -Xlint:all -Werror --release 22 -cp "$JAVA_BUILD/classes" -d "$JAVA_BUILD/test" java/src/test/java/com/ricemath/cheb/*.java
for jt in CoverageTest ErrorTest ReplayTest ThreadTest NativeTest FastTest; do
  java --enable-native-access=ALL-UNNAMED -Dricemath.cheb.lib="$PWD/target/release/libricemath_cheb_capi.so" -cp "$JAVA_BUILD/classes":"$JAVA_BUILD/test" "com.ricemath.cheb.$jt"
done

step "Java: jar for this platform, replay from the jar with no library property and no library path, pom.xml"
JAR_ROOT="$JAVA_BUILD/jarroot"
JAR_PLATFORM="linux-$(uname -m | sed 's/arm64/aarch64/')"
mkdir -p "$JAR_ROOT/native/$JAR_PLATFORM"
cp target/release/libricemath_cheb_capi.so "$JAR_ROOT/native/$JAR_PLATFORM/"
cp -r "$JAVA_BUILD/classes/." "$JAR_ROOT/"
jar --create --file "$JAVA_BUILD/ricemath-cheb.jar" -C "$JAR_ROOT" .
env -u RICEMATH_CHEB_LIB -u LD_LIBRARY_PATH java --enable-native-access=ALL-UNNAMED -cp "$JAVA_BUILD/ricemath-cheb.jar":"$JAVA_BUILD/test" com.ricemath.cheb.ReplayTest
# a platform that the jar does not hold: the error names the platform and the property
env -u RICEMATH_CHEB_LIB -u LD_LIBRARY_PATH java -Dos.name=Plan9 -Dos.arch=mips --enable-native-access=ALL-UNNAMED -cp "$JAVA_BUILD/ricemath-cheb.jar":"$JAVA_BUILD/test" com.ricemath.cheb.NativeTest
POM_VERSION=$(sed -n 's|^  <version>\(.*\)</version>|\1|p' java/pom.xml)
CARGO_VERSION=$(sed -n 's/^version = "\([^"]*\)"/\1/p' Cargo.toml | head -n 1)
[ "$POM_VERSION" = "$CARGO_VERSION" ] || fail "java/pom.xml version $POM_VERSION differs from Cargo.toml version $CARGO_VERSION"
for tag in groupId artifactId name description url licenses developers scm; do
  grep -q "<$tag>" java/pom.xml || fail "java/pom.xml has no <$tag>"
done
grep -q "maven-source-plugin" java/pom.xml && grep -q "maven-javadoc-plugin" java/pom.xml || fail "java/pom.xml lacks the source or javadoc jar"
if grep -q "<dependencies>" java/pom.xml; then fail "java/pom.xml must have no dependency"; fi
node -e 'const s=require("fs").readFileSync("java/pom.xml","utf8");const t=[];for(const m of s.replace(/<!--[\s\S]*?-->/g,"").matchAll(/<(\/?)([A-Za-z][\w.-]*)[^>]*?(\/?)>/g)){if(m[3])continue;if(m[1]){if(t.pop()!==m[2]){console.error("pom.xml not well formed at "+m[2]);process.exit(1)}}else t.push(m[2])}if(t.length){process.exit(1)}' || fail "java/pom.xml is not well formed"
javadoc -Xdoclint:all -Werror -quiet --release 22 -d "$JAVA_BUILD/doc" -sourcepath java/src/main/java com.ricemath.cheb

step "C#: restore with no package source, build with warnings as errors, format check, console tests (csharp/)"
if git ls-files csharp | grep -E '(^|/)(obj|bin)/' >/dev/null; then fail "csharp/ has a tracked file of an obj/ or bin/ folder"; fi
export DOTNET_CLI_TELEMETRY_OPTOUT=1 DOTNET_NOLOGO=1 DOTNET_SKIP_FIRST_TIME_EXPERIENCE=1
dotnet restore csharp/tests/RiceMath.Cheb.Tests.csproj
dotnet build csharp/tests/RiceMath.Cheb.Tests.csproj --no-restore -warnaserror
dotnet format csharp/src/RiceMath.Cheb.csproj --verify-no-changes --no-restore
dotnet format csharp/tests/RiceMath.Cheb.Tests.csproj --verify-no-changes --no-restore
RICEMATH_CHEB_LIB="$PWD/target/release/libricemath_cheb_capi.so" dotnet target/csharp/RiceMath.Cheb.Tests/bin/Debug/net10.0/RiceMath.Cheb.Tests.dll

step "C#: NuGet package with the C library of this platform, replay against the package (no library variable)"
case "$(uname -m)" in
  x86_64) cs_rid=linux-x64 ;;
  aarch64) cs_rid=linux-arm64 ;;
  *) fail "no NuGet runtime id for $(uname -m)" ;;
esac
cs_version=$(sed -n 's/^version = "\([^"]*\)"/\1/p' Cargo.toml | head -n 1)
[ -n "$cs_version" ] || fail "no version in Cargo.toml"
cs_native="$PWD/target/csharp/native"
rm -rf "$cs_native" target/nuget target/csharp/nuget-packages
mkdir -p "$cs_native/runtimes/$cs_rid/native" target/nuget
cp target/release/libricemath_cheb_capi.so "$cs_native/runtimes/$cs_rid/native/"
dotnet pack csharp/src/RiceMath.Cheb.csproj -c Release -warnaserror -p:NativeDir="$cs_native" -o target/nuget
cs_package="target/nuget/RiceMath.Cheb.$cs_version.nupkg"
[ -f "$cs_package" ] || fail "the package $cs_package is not built: the csproj version is not $cs_version"
python3 -I - "$cs_package" "$cs_version" "$cs_rid" <<'PY'
import re
import sys
import zipfile

path, version, rid = sys.argv[1:]
with zipfile.ZipFile(path) as z:
    names = z.namelist()
    nuspec = z.read(next(n for n in names if n.endswith(".nuspec"))).decode("utf-8")
for tag, want in (
    ("id", "RiceMath.Cheb"),
    ("version", version),
    ("license", "MIT OR Apache-2.0"),
    ("readme", "README.md"),
    ("projectUrl", "https://ricemath.com/"),
):
    if not re.search(r"<%s[^>]*>%s</%s>" % (tag, re.escape(want), tag), nuspec):
        raise SystemExit("gate: ERROR: package metadata <%s> is not %s" % (tag, want))
if not re.search(r"<repository [^>]*url=\"https://github.com/ricemath/ricemath-cheb\"", nuspec):
    raise SystemExit("gate: ERROR: package metadata has no repository url")
if "<dependency " in nuspec:
    raise SystemExit("gate: ERROR: the package has a dependency")
for need in ("README.md", "lib/net10.0/RiceMath.Cheb.dll", "lib/net10.0/RiceMath.Cheb.xml",
             "runtimes/%s/native/libricemath_cheb_capi.so" % rid):
    if need not in names:
        raise SystemExit("gate: ERROR: the package has no file " + need)
PY
export NUGET_PACKAGES="$PWD/target/csharp/nuget-packages"
export CHEB_PACKAGE_VERSION="$cs_version"
dotnet restore csharp/package-tests/RiceMath.Cheb.PackageTests.csproj --source "$PWD/target/nuget"
dotnet build csharp/package-tests/RiceMath.Cheb.PackageTests.csproj --no-restore -warnaserror
dotnet format csharp/package-tests/RiceMath.Cheb.PackageTests.csproj --verify-no-changes --no-restore
(unset RICEMATH_CHEB_LIB LD_LIBRARY_PATH; dotnet target/csharp/RiceMath.Cheb.PackageTests/bin/Debug/net10.0/RiceMath.Cheb.PackageTests.dll)
unset NUGET_PACKAGES CHEB_PACKAGE_VERSION

step "NuGet workflow: only a v tag publishes, from environment nuget"
python3 -I - .github/workflows/nuget.yml <<'PY'
import re
import sys
from pathlib import Path

text = Path(sys.argv[1]).read_text(encoding="utf-8")
problems = []
if not re.search(r"^    tags: \['v\*'\]$", text, re.M):
    problems.append("the push trigger must be tags: ['v*']")
if re.search(r"^  (pull_request|schedule)", text, re.M):
    problems.append("only a tag push and a manual start may run the workflow")
for number, line in enumerate(text.splitlines(), start=1):
    match = re.match(r"^\s*(?:-\s*)?uses:\s*(\S+)", line)
    if match:
        target = match.group(1)
        if not re.fullmatch(r"[\w.-]+/[\w./-]+@[0-9a-f]{40}", target):
            problems.append("line %d: action is not pinned to a full commit id: %s" % (number, target))
        if target.startswith("ricemath/") or ".github/workflows/" in target:
            problems.append("line %d: uses names a workflow of another repository: %s" % (number, target))
publish = text.split("\n  publish:\n")[-1] if "\n  publish:\n" in text else ""
if not publish:
    problems.append("no job publish")
else:
    if "github.event_name == 'push' && startsWith(github.ref, 'refs/tags/v')" not in publish:
        problems.append("publish must run only on a v tag push")
    if not re.search(r"^    environment: nuget$", publish, re.M):
        problems.append("publish must use the environment nuget")
before = text.split("\n  publish:\n")[0]
if re.search(r"dotnet nuget push", before):
    problems.append("only the publish job may push")
if problems:
    raise SystemExit("gate: ERROR: nuget.yml: " + "; ".join(problems))
PY

mkdir -p target/capi

step "C library: C99 smoke test"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/smoke.c target/release/libricemath_cheb_capi.a -ldl -lpthread -lm -o target/capi/smoke
target/capi/smoke

step "C library: header is valid C++11"
printf '#include "ricemath_cheb.h"\n' | c++ -std=c++11 -Wall -Wextra -Werror -fsyntax-only -I capi/include -x c++ -

step "C library: example of docs/c-api.md, static and shared library, output as in the document"
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c target/release/libricemath_cheb_capi.a -ldl -lpthread -lm -o target/capi/example
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c -L target/release -lricemath_cheb_capi -lm -o target/capi/example-shared
awk '
  /^<!-- expected output of capi\/examples\/example.c -->$/ { marker = 1; next }
  marker && /^```text$/ { block = 1; next }
  block && /^```$/ { exit }
  block { print }
' docs/c-api.md > target/capi/example.expected
test -s target/capi/example.expected
target/capi/example > target/capi/example.actual
diff -u target/capi/example.expected target/capi/example.actual
LD_LIBRARY_PATH=target/release target/capi/example-shared > target/capi/example-shared.actual
diff -u target/capi/example.expected target/capi/example-shared.actual

step "WebAssembly: module builds; types check and fixture replay under Node, same bits as the native build (f64 and f32)"
cargo build --offline --locked $J --release --target wasm32-unknown-unknown -p ricemath-cheb-wasm
mkdir -p target/wasm
cp target/wasm32-unknown-unknown/release/ricemath_cheb_wasm.wasm target/wasm/ricemath_cheb_wasm.wasm
node wasm/tests/check-types.mjs target/wasm/ricemath_cheb_wasm.wasm
cargo run --offline --locked $J --quiet --release -p ricemath-cheb-wasm --example fixture_results > target/wasm/fixture_results.tsv
cargo run --offline --locked $J --quiet --release -p ricemath-cheb-wasm --example fixture_results -- --uncertainty-cases > target/wasm/fixture_results_u.tsv
python3 -I -c 'import sys; from pathlib import Path; [sys.stdout.buffer.write(Path(p).read_bytes()) for p in sys.argv[1:]]' target/wasm/fixture_results.tsv target/wasm/fixture_results_u.tsv | node wasm/tests/replay.mjs target/wasm/ricemath_cheb_wasm.wasm
RICEMATH_CHEB_WASM="$PWD/target/wasm/ricemath_cheb_wasm.wasm" node --test wasm/tests/readme.mjs

step "WebAssembly: example of docs/wasm.md, output as in the document"
node wasm/js/example.mjs target/wasm/ricemath_cheb_wasm.wasm > target/wasm/example.actual
awk '
  /^<!-- expected output of wasm\/js\/example.mjs -->$/ { marker = 1; next }
  marker && /^```text$/ { block = 1; next }
  block && /^```$/ { exit }
  block { print }
' docs/wasm.md > target/wasm/example.expected
test -s target/wasm/example.expected
diff -u target/wasm/example.expected target/wasm/example.actual

export GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=-trimpath
step "Go: build, vet, standard library only (go/)"
test ! -e go/go.sum
! grep -q '^require' go/go.mod
(cd go && go build ./... && go vet -tags ricemath_capi ./...)
for f in go/testdata/fixtures/*.tsv; do
  cmp "$f" "tests/fixtures/${f##*/}" || { echo "fixture copy differs: $f and tests/fixtures/${f##*/}"; exit 1; }
done
step "Go: gofumpt -l and goimports -l print nothing"
for tool in gofumpt goimports; do
  out=$("$tool" -l go)
  if [ -n "$out" ]; then printf '%s\n' "$out"; exit 1; fi
done
step "Go: staticcheck and golangci-lint"
(cd go && staticcheck -tags ricemath_capi ./...)
(cd go && golangci-lint run --build-tags ricemath_capi ./...)
step "Go: tests with the race detector, benchmarks once"
(cd go && CGO_ENABLED=1 go test -tags ricemath_capi -race -count=1 ./... && CGO_ENABLED=1 go test -tags ricemath_capi -run '^$' -bench . -benchtime 1x ./...)
step "Go: cross builds linux/arm64 darwin/arm64 windows/amd64 js/wasm, big-endian linux/s390x"
for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
  (cd go && CGO_ENABLED=0 GOOS=${pair%/*} GOARCH=${pair#*/} go build ./...)
done
(cd go && CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...)
step "Go: the module alone (a copy of go/ outside the repository)"
go_alone=$(mktemp -d)
git archive --format=tar -o "$go_alone/go.tar" HEAD go
tar -xf "$go_alone/go.tar" -C "$go_alone"
(cd "$go_alone/go" && unset RICEMATH_REPO_TESTS && export CGO_ENABLED=0 \
  && test "$(go list -m)" = ricemath.com/cheb \
  && go build ./... && go vet ./... && go test -count=1 ./... && go mod tidy -diff)
rm -rf "$go_alone"

step "Fortran: build and tests with warnings as errors, fixture replay, example output (fortran/)"
bash fortran/tools/check.sh

step "COBOL: build and tests with GnuCOBOL, fixture replay, error cases, example output (cobol/)"
bash cobol/tools/check.sh

# Ada (ada/): each step prints one SKIPPED line when its tool is missing.
ADA_OBJ=$PWD/target/ada
step "R: install the package from a copy of r/ and run the testthat tests"
Rscript -e 'library(testthat)' >/dev/null 2>&1 || fail "required R package testthat is not installed"
r_work=$(mktemp -d)
mkdir -p "$r_work/lib"
cp -r r "$r_work/r"
RICEMATH_CHEB_DIR="$PWD/target/release" RICEMATH_CHEB_INCLUDE="$PWD/capi/include" \
  R CMD INSTALL --no-docs --library="$r_work/lib" "$r_work/r"
(cd r/tests/testthat && R_LIBS="$r_work/lib" Rscript -e 'library(testthat); library(ricemathcheb); res <- as.data.frame(test_dir(".", reporter = "summary", stop_on_failure = TRUE)); stopifnot(sum(res$failed) == 0, sum(res$error) == 0)')

step "Ada: build with warnings as errors (ada/)"
require_tool gprbuild
gprbuild -q -P ada/ricemath_cheb.gpr -XRICEMATH_OBJ=$ADA_OBJ
step "Ada: gnatformat --check"
if command -v gnatformat >/dev/null 2>&1; then
  gnatformat --check -P ada/ricemath_cheb.gpr -XRICEMATH_OBJ=$ADA_OBJ
else
  echo "SKIPPED: gnatformat"
fi
step "Ada: gnatcheck"
# The tool lives in a folder that is not on the default PATH.
if [ -d "$HOME/.local/opt/gnatcheck/gate-bin" ]; then
  PATH="$HOME/.local/opt/gnatcheck/gate-bin:$PATH"; export PATH
fi
if command -v gnatcheck >/dev/null 2>&1; then
  # gnatcheck -q prints nothing on a finding; the findings are in gnatcheck.out in the object folder.
  # Remove an old file first so that this run cannot print findings of an earlier run.
  GNATCHECK_OUT="$ADA_OBJ/gnatcheck.out"
  rm -f "$GNATCHECK_OUT"
  if ! gnatcheck -q -P ada/ricemath_cheb.gpr -XRICEMATH_OBJ=$ADA_OBJ -rules -from="$PWD/ada/gnatcheck.rules"; then
    if [ -f "$GNATCHECK_OUT" ] && grep -E '^[^[:space:]].*:[0-9]+:[0-9]+' "$GNATCHECK_OUT"; then
      echo "gnatcheck findings (file:line:column, rule) from $GNATCHECK_OUT:"
      grep -E '^[^[:space:]].*:[0-9]+:[0-9]+' "$GNATCHECK_OUT"
    else
      echo "gnatcheck found a problem, but $GNATCHECK_OUT has no finding line (file:line:column)."
      echo "gnatcheck output looked for at: $GNATCHECK_OUT"
      [ -f "$GNATCHECK_OUT" ] && cat "$GNATCHECK_OUT"
    fi
    fail "gnatcheck reported rule violations (see the findings above)"
  fi
else
  echo "SKIPPED: gnatcheck"
fi
step "Ada: gnatprove level 2, silver (SPARK units)"
if command -v gnatprove >/dev/null 2>&1; then
  gnatprove -P ada/ricemath_cheb.gpr -XRICEMATH_OBJ=$ADA_OBJ --level=2 --mode=silver
else
  echo "SKIPPED: gnatprove"
fi
step "Ada: AUnit tests for Float and Long_Float (the output ends with the count of tests run)"
require_tool gprbuild
gprls -P aunit >/dev/null 2>&1 || fail "required Ada library AUnit is not found (the project aunit.gpr is not on GPR_PROJECT_PATH: $GPR_PROJECT_PATH)"
# A new build folder for each run: gprbuild does not build again when only a switch changes.
ADA_TESTS=$(mktemp -d "$PWD/target/ada-tests.XXXXXX")
gprbuild -q -P ada/ricemath_cheb.gpr --implicit-with=aunit -XRICEMATH_TESTS=yes -XRICEMATH_OBJ="$ADA_TESTS"
# The program reads Cargo.toml, so it runs from the repository root. A failed test sets a non-zero exit status.
"$ADA_TESTS"_tests/test_main

perl_files() { find perl -type f \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name Makefile.PL \) | sort; }

step "Perl: perl -c and podchecker (perl/)"
for f in $(perl_files); do
  perl -Iperl/lib -c "$f"
done
for f in $(perl_files | grep '\.pm$'); do
  podchecker -warnings -warnings "$f"
done

step "Perl: perlcritic severity 3 with perl/.perlcriticrc"
perlcritic --profile perl/.perlcriticrc $(perl_files)
bad=$(grep -nE '## *no critic' $(perl_files) | grep -vE '## *no critic *\([A-Za-z:]+\) -- .+' || true)
if [ -n "$bad" ]; then
  echo "no critic without a named policy and a reason:"; echo "$bad"; exit 1
fi

step "Perl: perltidy -st shows no change"
for f in $(perl_files); do
  perltidy --profile=perl/.perltidyrc -st "$f" | diff -u "$f" -
done

step "Perl: tests under prove"
cargo build --offline --locked $J --release -p ricemath-cheb-capi
mkdir -p target/perl
cargo run --offline --locked $J --quiet -p ricemath-cheb-wasm --example fixture_results > target/perl/fixture_results.tsv
RICEMATH_CHEB_LIB="$PWD/target/release/libricemath_cheb_capi.so" RICEMATH_CHEB_RESULTS="$PWD/target/perl/fixture_results.tsv" prove -I perl/lib -r perl/t

step "Perl: standalone CPAN tarball test outside the repository"
cpan_src=$(mktemp -d)
cpan_out=$(mktemp -d)
cp -R perl/. "$cpan_src/"
cpan_lib="$PWD/target/release/libricemath_cheb_capi.so"
(cd "$cpan_src" && perl Makefile.PL && make distcheck && make dist)
tar -xzf "$cpan_src/Math-RiceMath-Cheb-v0.1.2.tar.gz" -C "$cpan_out"
(cd "$cpan_out/Math-RiceMath-Cheb-v0.1.2" && perl Makefile.PL && RICEMATH_CHEB_LIB="$cpan_lib" make test)
(cd "$cpan_out/Math-RiceMath-Cheb-v0.1.2" && grep -q '"bugtracker"' META.json && grep -q '"author"' META.json && grep -q 'ricemath/ricemath-cheb.git' META.json && grep -q '"meta-spec"' META.json)

step "Python: maturin wheel build, install and replay through the pyo3 module"
command -v maturin >/dev/null 2>&1 || fail "required tool maturin is not installed"
{
  bash tools/python/stage_licences.sh
  cmp python/LICENSE-MIT LICENSE-MIT
  cmp python/NOTICE NOTICE
  cmp python/LICENSE-APACHE LICENSE-APACHE
  rm -rf target/wheels target/wheel-run python/pyrmathcheb/_lib
  mkdir -p target/wheels target/wheel-run python/pyrmathcheb/_lib
  # The ctypes layer of the wheel loads the C library from pyrmathcheb/_lib/: copy it there for the build only.
  cargo build --offline --locked $J --release -p ricemath-cheb-capi
  cp target/release/libricemath_cheb_capi.so python/pyrmathcheb/_lib/
  (cd python && CARGO_TARGET_DIR=../target/pyo3 nice -n 10 maturin build --quiet --release --offline --locked $J --out ../target/wheels) \
    || { rm -rf python/pyrmathcheb/_lib; exit 1; }
  rm -rf python/pyrmathcheb/_lib
  WHEELS=$(find target/wheels -name '*.whl' | sort)
  if [ "$(printf '%s\n' "$WHEELS" | grep -c .)" != 1 ]; then echo "expected exactly one wheel: $WHEELS"; exit 1; fi
  case "$(basename "$WHEELS")" in
    pyrmathcheb-0.1.2-cp311-abi3-*.whl) ;;
    *) echo "unexpected wheel name (not abi3 cp311): $WHEELS"; exit 1 ;;
  esac
  python3 tools/python/check_wheel_licences.py target/wheels
  python3 -m venv --clear --system-site-packages target/wheel-venv
  target/wheel-venv/bin/python -m pip install --quiet --no-deps --no-index --force-reinstall "$WHEELS"
  cargo run --offline --locked $J --quiet -p ricemath-cheb-wasm --example fixture_results > target/wheel-run/fixture_results.tsv
  cargo run --offline --locked $J --quiet -p ricemath-cheb-wasm --example fixture_results -- --uncertainty-cases > target/wheel-run/fixture_results_u.tsv
  # Run from a folder outside python/ with no library variable and no PYTHONPATH: the wheel must load its own modules.
  (cd target/wheel-run && env -u RICEMATH_CHEB_LIB -u PYTHONPATH RICEMATH_CHEB_RESULTS="$PWD/fixture_results.tsv" RICEMATH_CHEB_UNCERTAINTY_RESULTS="$PWD/fixture_results_u.tsv" \
    PYRMATHCHEB_REQUIRE_PYO3=1 timeout 60 ../wheel-venv/bin/python ../../python/tests/test_replay.py | tee replay.out)
  grep -q '^package: .*/target/wheel-venv/.*/site-packages/pyrmathcheb/__init__\.py$' target/wheel-run/replay.out || { echo "replay did not use the installed wheel"; exit 1; }
  grep -q '^backend: pyrmathcheb\._native_pyo3$' target/wheel-run/replay.out || { echo "replay did not use the pyo3 module"; exit 1; }
  (cd target/wheel-run && env -u RICEMATH_CHEB_LIB -u PYTHONPATH PYRMATHCHEB_WHEEL="../../$WHEELS" PYRMATHCHEB_ROOT=../.. \
    timeout 60 ../wheel-venv/bin/python ../../python/tests/test_pyo3_wheel.py)
}

step "Python: pyo3 package (python/pyo3): outside the root workspace, fmt, build, clippy, error class tests"
PYO3_TOML=python/pyo3/Cargo.toml
cargo metadata --offline --locked --no-deps --format-version 1 | python3 -I -c '
import json, sys
names = [p["name"] for p in json.load(sys.stdin)["packages"]]
if "pyrmathcheb-pyo3" in names:
    raise SystemExit("the root workspace includes python/pyo3: " + " ".join(names))
'
cargo fmt --manifest-path "$PYO3_TOML" --check
cargo build --offline --locked $J --manifest-path "$PYO3_TOML" --target-dir target/pyo3
cargo clippy --offline --locked $J --manifest-path "$PYO3_TOML" --target-dir target/pyo3 --all-targets -- -D warnings
cargo build --offline --locked $J --release -p ricemath-cheb-capi
env -u PYTHONPATH PYRMATHCHEB_PYO3_MODULE="$PWD/target/pyo3/debug/lib_native_pyo3.so" \
  RICEMATH_CHEB_LIB="$PWD/target/release/libricemath_cheb_capi.so" PYTHONPATH="$PWD/python" \
  timeout 60 python3 python/tests/test_pyo3_errors.py
env -u PYTHONPATH PYRMATHCHEB_PYO3_MODULE="$PWD/target/pyo3/debug/lib_native_pyo3.so" \
  RICEMATH_CHEB_LIB="$PWD/target/release/libricemath_cheb_capi.so" PYTHONPATH="$PWD/python" \
  timeout 60 python3 python/tests/test_pyo3_parity.py

step "Python: keep.rs lists every C export (tools/gen_keep.py)"
python3 -I tools/gen_keep.py --self-test
python3 -I tools/gen_keep.py --check

step "Python: source package holds the Rust sources and no built library; install it and replay"
rm -rf target/sdist-out
CARGO_TARGET_DIR="$PWD/target/pyo3" nice -n 10 bash tools/python/build_sdist.sh target/sdist-out
python3 -I - target/sdist-out <<'PY'
import sys
import tarfile
from pathlib import Path

archives = sorted(Path(sys.argv[1]).glob("*.tar.gz"))
if len(archives) != 1:
    raise SystemExit(f"expected one source package, found {archives}")
with tarfile.open(archives[0]) as tar:
    names = tar.getnames()
top = names[0].split("/")[0]
for need in ("Cargo.toml", "Cargo.lock", "LICENSE-MIT", "LICENSE-APACHE", "src/lib.rs",
             "capi/Cargo.toml", "capi/src/lib.rs", "python/pyo3/Cargo.toml",
             "python/pyo3/src/lib.rs", "python/pyo3/src/keep.rs"):
    if f"{top}/{need}" not in names:
        raise SystemExit(f"source package lacks {need}")
bad = [n for n in names if n.lower().endswith((".so", ".dylib", ".dll", ".a", ".lib", ".pyd"))]
if bad:
    raise SystemExit(f"source package holds built files: {bad}")
PY
RICEMATH_CHEB_UNCERTAINTY_RESULTS="$PWD/target/wheel-run/fixture_results_u.tsv" \
  timeout 120 bash tools/python/sdist_install_check.sh target/sdist-out target/wheel-run/fixture_results.tsv

step "Python: pyo3 module checks with the free-threaded feature"
cargo check --offline --locked $J --manifest-path python/pyo3/Cargo.toml --target-dir target/pyo3 --no-default-features --features free-threaded

step "MATLAB: generated files match the C header"
python3 -I tools/matlab/gen_mex.py --check

step "MATLAB: miss_hit mh_style, mh_lint, mh_metric --ci (matlab/)"
bad=$(grep -rnE 'mh:ignore_style|pragma Justify' matlab --include='*.m' | grep -vE 'mh:ignore_style +-- +.+|pragma Justify\([^)]*, *"[^"]+" *, *"[^"]+"\)' || true)
if [ -n "$bad" ]; then echo "lint exception without a reason:"; echo "$bad"; exit 1; fi
for t in mh_style mh_lint mh_metric; do
  if [ "$t" = mh_metric ]; then "$t" --ci matlab; else "$t" matlab; fi
done

step "MATLAB: MEX gateway C lint"
M_INC="-Icapi/include -Imatlab/src -Imatlab/generated"; M_SYS="$(mkoctfile -p OCTINCLUDEDIR)"
M_W="-Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla"
gcc -std=c99 $M_W $M_INC -isystem "$M_SYS" -c matlab/src/mex_core.c -o /dev/null
clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet matlab/src/mex_core.c -- -std=c99 $M_INC -isystem "$M_SYS"
# Check the C API of mex.h; do not select its C++ API configurations.
cppcheck --error-exitcode=1 --enable=warning,style,performance,portability --inline-suppr --std=c99 --language=c -U__cplusplus -q $M_INC -I "$M_SYS" matlab/src/mex_core.c

step "MATLAB: mkoctfile --mex build and Octave tests"
cargo build --offline --locked $J --release -p ricemath-cheb-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_cheb_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_cheb_mex.mex
cargo run --offline --locked $J --quiet -p ricemath-cheb-wasm --example fixture_results > target/matlab/fixture_results.tsv
cargo run --offline --locked $J --quiet -p ricemath-cheb-wasm --example fixture_results -- --uncertainty-cases >> target/matlab/fixture_results.tsv
# test_pkg rejects a package folder in the source tree; give Octave a temporary folder outside it.
OCT_TMP="${TMPDIR:-/tmp}"
case "$(realpath -m "$OCT_TMP")/" in "$PWD"/*) OCT_TMP="$(mktemp -d /tmp/ricemath-octave.XXXXXX)" ;; esac
TMPDIR="$OCT_TMP" RICEMATH_CHEB_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"

step "Excel: functions.json matches the JSDoc"
if [ -f excel/tools/addin.mjs ]; then
  node excel/tools/addin.mjs functions-json --check
else echo "SKIPPED: excel/tools/addin.mjs is not present"; fi

step "Excel: tsc --strict --noEmit"
tsc -p excel/tsconfig.json --noEmit
tsc --strict --noEmit --target ES2022 --module NodeNext --erasableSyntaxOnly --rewriteRelativeImportExtensions --verbatimModuleSyntax --noUncheckedIndexedAccess --types node --typeRoots "$JS_TOOLS/node_modules/@types" excel/tests/*.test.ts

step "Excel: eslint (typescript-eslint strict) and prettier --check"
bad=$(grep -rnE 'eslint-disable' excel --include='*.ts' --include='*.mjs' | grep -vE '// eslint-disable-next-line +[@a-zA-Z0-9_/-]+(, *[@a-zA-Z0-9_/-]+)* -- +[^[:space:]].*' || true)
if [ -n "$bad" ]; then echo "eslint-disable without named rules and a reason:"; echo "$bad"; exit 1; fi
eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests
prettier --config excel/package.json --check excel

step "Excel: manifest check"
if [ -f excel/manifest.xml ]; then
  node excel/tools/addin.mjs check-manifest
else echo "SKIPPED: excel/manifest.xml is not present"; fi

step "Excel: custom functions under Node over the wasm module"
RICEMATH_CHEB_WASM="$PWD/target/wasm/ricemath_cheb_wasm.wasm" RICEMATH_CHEB_RESULTS="$PWD/target/wasm/fixture_results.tsv" RICEMATH_CHEB_UNCERTAINTY_RESULTS="$PWD/target/wasm/fixture_results_u.tsv" node --experimental-strip-types --test excel/tests/*.test.ts

step "Excel: add-in build"
if [ -f excel/tools/addin.mjs ]; then
  node excel/tools/addin.mjs build target/excel/dist
else echo "SKIPPED: excel/tools/addin.mjs is not present"; fi

XLL_CC=x86_64-w64-mingw32-gcc
XLL_TARGET=x86_64-pc-windows-gnu
XLL_FLAGS="-std=c11 -O2 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -Icapi/include -Iexcel-xll/src"
step "XLL: capi static library (windows-gnu)"
cargo build --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-cheb-capi
step "XLL: cross build with -Werror"
mkdir -p target/xll
NATIVE=$(cargo rustc --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-cheb-capi --crate-type staticlib -- --print native-static-libs 2>&1 | sed -n 's/.*native-static-libs: //p')
NATIVE=${NATIVE:--lkernel32 -ladvapi32 -lntdll -luserenv -lws2_32 -lbcrypt}
XLL_LIB="target/$XLL_TARGET/release/libricemath_cheb_capi.a"
# Keep the GCC runtime in each binary so Excel and Wine need no compiler DLL.
$XLL_CC $XLL_FLAGS -static-libgcc -shared excel-xll/src/xll.c "$XLL_LIB" $NATIVE -o target/xll/ricemath_cheb.xll
$XLL_CC $XLL_FLAGS -static-libgcc excel-xll/tests/harness.c "$XLL_LIB" $NATIVE -o target/xll/harness.exe
step "XLL: clang-tidy and cppcheck"
XLL_SYS=$($XLL_CC -print-sysroot)/include
if [ ! -f "$XLL_SYS/windows.h" ]; then XLL_SYS=/usr/x86_64-w64-mingw32/include; fi
clang-tidy --config-file=excel-xll/.clang-tidy --quiet excel-xll/src/xll.c excel-xll/tests/harness.c -- --target=x86_64-w64-mingw32 -std=c11 -Icapi/include -Iexcel-xll/src -isystem "$XLL_SYS"
cppcheck --platform=win64 --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c11 --quiet -Icapi/include -Iexcel-xll/src excel-xll/src/xll.c excel-xll/tests/harness.c
step "XLL: UDF harness under wine"
cargo run --offline --locked $J --quiet -p ricemath-cheb-wasm --example fixture_results > target/xll/fixture_results.tsv
cargo run --offline --locked $J --quiet -p ricemath-cheb-wasm --example fixture_results -- --uncertainty-cases >> target/xll/fixture_results.tsv
WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" wine target/xll/harness.exe target/xll/ricemath_cheb.xll target/xll/fixture_results.tsv tests/fixtures

step "bibliography: register, method sections and generated files (tools/bibliography.py)"
python3 -I -m unittest discover -s tests/bibliography
python3 -I tools/bibliography.py --check

step "user text: no plan row, no task name in the pages, the citations or the doc comments"
python3 -I tools/check_user_text.py --self-test
python3 -I tools/check_user_text.py

step "Kotlin package tests"
if [ -f kotlin/gate.sh ]; then bash kotlin/gate.sh; else echo "Kotlin: no kotlin/gate.sh, the package is in preparation"; fi
step "PHP package tests"
if [ -f php/gate.sh ]; then bash php/gate.sh; else echo "PHP: no php/gate.sh, the package is in preparation"; fi
step "Swift package tests"
if [ -f swift/gate.sh ]; then bash swift/gate.sh; else echo "Swift: no swift/gate.sh, the package is in preparation"; fi
step "Visual Basic package tests"
if [ -f vb/gate.sh ]; then bash vb/gate.sh; else echo "Visual Basic: no vb/gate.sh, the package is in preparation"; fi

printf '\nGATE GREEN\n'
