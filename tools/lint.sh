#!/bin/sh
# Lint of the languages other than Rust and Python: tools/lint.sh [--all | --list | LANGUAGE ...]
# With no argument it takes the languages whose folder has a change that no shared branch has. It builds nothing.
# A missing tool is an error. The gate runs it with --all.
set -u
cd "$(dirname "$0")/.." || exit 1
for place in "$HOME/.local/bin" "$HOME/.local/opt/gnatcheck/gate-bin" "$HOME/.local/rlang/bin" "$HOME/perl5/bin"; do
    PATH="$PATH:$place"
done
JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"
PATH="$JS_TOOLS/node_modules/.bin:$PATH:$HOME/.local/go/bin:$HOME/go/bin"
export PATH LC_ALL=C.UTF-8
export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
export GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=-trimpath
OUT=$(mktemp -d) || exit 1
trap 'rm -rf "$OUT"' EXIT
COBOL_FORM=-free
LANGUAGES="capi wasm go ada r java csharp fortran cobol perl matlab excel excel-xll kotlin php swift vb"

# The files with a change: commits that only this branch and its own task branch have, and the working tree.
changed() {
    git log --format= --name-only HEAD --not --exclude='origin/task/*' --remotes=origin
    git diff --name-only HEAD
    git ls-files --others --exclude-standard
}

files() { # files FOLDER PATTERN...: tracked and new files below the folder
    folder=$1; shift
    for pattern in "$@"; do git ls-files --cached --others --exclude-standard -- "$folder/$pattern"; done | sort -u
}

perl_files() { files perl '*.pm' '*.t' '*.pl' 'Makefile.PL'; }

lint_capi() {
    C_INC="-I capi/include"; C_HEADERS="capi/include/*.h"; C_FILES=$(find capi -name '*.c' 2>/dev/null | sort || true)
    if [ -z "$C_FILES" ]; then echo "C: no C files in capi"
    else
      W="-Wall -Wextra -Wpedantic -Werror"
      for f in $C_FILES; do gcc -std=c99 $W -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $C_INC -c "$f" -o /dev/null; done
      for h in $C_HEADERS; do echo "#include \"$h\"" | gcc -std=c11 $W -fsyntax-only -I . -x c -; echo "#include \"$h\"" | g++ -std=c++11 $W -fsyntax-only -I . -x c++ -; done
      clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet $C_FILES -- -std=c99 $C_INC
      cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $C_INC $C_FILES
    fi
}

lint_wasm() {
    for f in $(files wasm '*.js' '*.mjs'); do node --check "$f" || return 1; done
    if [ -n "$(files wasm 'js/*.js')" ]; then tsc -p tools/lint/tsconfig.lint.json; fi
}

lint_go() {
    for tool in gofumpt goimports; do
      out=$("$tool" -l go)
      if [ -n "$out" ]; then printf '%s\n' "$out"; exit 1; fi
    done
    (cd go && go vet ./... && golangci-lint run --config .golangci.yml ./...)
}

lint_ada() {
    gnatformat --check -P ada/ricemath_cheb.gpr -XRICEMATH_OBJ="$OUT/ada"
    for p in $(files ada '*.gpr'); do
        gnatcheck -P "$p" -XRICEMATH_OBJ="$OUT/ada" -rules -from="$PWD/ada/gnatcheck.rules" || return 1
    done
}

lint_r() {
    Rscript -e 'for (f in list.files("r", "[.]R$", recursive = TRUE, full.names = TRUE)) parse(f)' >/dev/null || return 1
    Rscript -e 'e <- new.env(); for (f in list.files("r/R", full.names = TRUE)) sys.source(f, e)
        x <- character(); codetools::checkUsageEnv(e, report = function(m) x <<- c(x, m), suppressLocalUnused = FALSE)
        x <- grep("no visible|C_", x, value = TRUE, invert = TRUE); cat(x, sep = ""); quit(status = length(x) > 0)'
}

lint_java() {
    javac -Xlint:all -Werror --release 22 -d "$OUT/java" java/src/main/java/com/ricemath/cheb/*.java
    javac -Xlint:all -Werror --release 22 -cp "$OUT/java" -d "$OUT/java-test" java/src/test/java/com/ricemath/cheb/*.java
    javadoc -Xdoclint:all -Werror -quiet --release 22 -d "$OUT/java-doc" -sourcepath java/src/main/java com.ricemath.cheb
}

lint_csharp() {
    DOTNET_CLI_TELEMETRY_OPTOUT=1 DOTNET_NOLOGO=1 dotnet format whitespace csharp --folder --verify-no-changes
}

lint_fortran() {
    todo=$(files fortran 'src/*.f90')
    while [ -n "$todo" ]; do
        wait=
        for f in $todo; do
            gfortran -std=f2018 -ffree-line-length-none -Wall -Wextra -Werror -fsyntax-only -J "$OUT" -I "$OUT" "$f" 2>"$OUT/diagnostics" || wait="$wait $f"
        done
        [ "$(echo $wait)" != "$(echo $todo)" ] || { cat "$OUT/diagnostics" >&2; return 1; }
        todo=$wait
    done
}

lint_cobol() {
    books=$(files cobol '*.cpy' | sed 's|/[^/]*$||; s|^|-I |' | sort -u)
    for f in $(files cobol '*.cbl' '*.cob'); do
        cobc -fsyntax-only -Wall $COBOL_FORM $books "$f" || return 1
    done
}

lint_perl() {

    for f in $(perl_files); do
      perl -Iperl/lib -c "$f"
    done
    for f in $(perl_files | grep '\.pm$'); do
      podchecker -warnings -warnings "$f"
    done

    perlcritic --profile perl/.perlcriticrc $(perl_files)
    bad=$(grep -nE '## *no critic' $(perl_files) | grep -vE '## *no critic *\([A-Za-z:]+\) -- .+' || true)
    if [ -n "$bad" ]; then
      echo "no critic without a named policy and a reason:"; echo "$bad"; exit 1
    fi

    for f in $(perl_files); do
      perltidy --profile=perl/.perltidyrc -st "$f" | diff -u "$f" -
    done
}

lint_matlab() {
    bad=$(grep -rnE 'mh:ignore_style|pragma Justify' matlab --include='*.m' | grep -vE 'mh:ignore_style +-- +.+|pragma Justify\([^)]*, *"[^"]+" *, *"[^"]+"\)' || true)
    if [ -n "$bad" ]; then echo "lint exception without a reason:"; echo "$bad"; exit 1; fi
    for t in mh_style mh_lint mh_metric; do
      if [ "$t" = mh_metric ]; then "$t" --ci matlab; else "$t" matlab; fi
    done

    M_INC="-Icapi/include -Imatlab/src -Imatlab/generated"; M_SYS="$(mkoctfile -p OCTINCLUDEDIR)"
    M_W="-Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla"
    gcc -std=c99 $M_W $M_INC -isystem "$M_SYS" -c matlab/src/mex_core.c -o /dev/null
    clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet matlab/src/mex_core.c -- -std=c99 $M_INC -isystem "$M_SYS"
    # Check the C API of mex.h; do not select its C++ API configurations.
    cppcheck --error-exitcode=1 --enable=warning,style,performance,portability --inline-suppr --std=c99 --language=c -U__cplusplus -q $M_INC -I "$M_SYS" matlab/src/mex_core.c
}

lint_excel() {
    tsc -p excel/tsconfig.json --noEmit
    tsc --strict --noEmit --target ES2022 --module NodeNext --erasableSyntaxOnly --rewriteRelativeImportExtensions --verbatimModuleSyntax --noUncheckedIndexedAccess --types node --typeRoots "$JS_TOOLS/node_modules/@types" excel/tests/*.test.ts

    bad=$(grep -rnE 'eslint-disable' excel --include='*.ts' --include='*.mjs' | grep -vE '// eslint-disable-next-line +[@a-zA-Z0-9_/-]+(, *[@a-zA-Z0-9_/-]+)* -- +[^[:space:]].*' || true)
    if [ -n "$bad" ]; then echo "eslint-disable without named rules and a reason:"; echo "$bad"; exit 1; fi
    eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests
    prettier --config excel/package.json --check excel
}

lint_excel_xll() {
    XLL_CC=x86_64-w64-mingw32-gcc
    XLL_SYS=$($XLL_CC -print-sysroot)/include
    if [ ! -f "$XLL_SYS/windows.h" ]; then XLL_SYS=/usr/x86_64-w64-mingw32/include; fi
    clang-tidy --config-file=excel-xll/.clang-tidy --quiet excel-xll/src/xll.c excel-xll/tests/harness.c -- --target=x86_64-w64-mingw32 -std=c11 -Icapi/include -Iexcel-xll/src -isystem "$XLL_SYS"
    cppcheck --platform=win64 --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c11 --quiet -Icapi/include -Iexcel-xll/src excel-xll/src/xll.c excel-xll/tests/harness.c
}

lint_kotlin() {
    javac --release 22 -d "$OUT/kotlin-java" java/src/main/java/com/ricemath/cheb/*.java
    kotlinc -Werror -jvm-target 22 -cp "$OUT/kotlin-java" -d "$OUT/kotlin" kotlin/src/main/kotlin/com/ricemath/cheb/kotlin/*.kt
    kotlinc -Werror -jvm-target 22 -cp "$OUT/kotlin-java:$OUT/kotlin" -d "$OUT/kotlin-test" kotlin/src/test/kotlin/*.kt
}

lint_php() {
    for f in $(files php '*.php'); do php -l "$f" || return 1; done
}

lint_swift() {
    swiftc -typecheck -warnings-as-errors -module-cache-path "$OUT/swift-cache" -I swift/Sources/CRiceMathCheb swift/Sources/RiceMathCheb/*.swift
}

lint_vb() {
    DOTNET_CLI_TELEMETRY_OPTOUT=1 DOTNET_NOLOGO=1 dotnet format whitespace vb --folder --verify-no-changes
}

case "${1-}" in
    --all | --list) selected=$LANGUAGES ;;
    "") selected=$(changed | cut -d/ -f1 | sort -u) ;;
    *) selected=$* ;;
esac
for language in $LANGUAGES; do
    [ -d "$language" ] && printf '%s\n' $selected | grep -qx "$language" || continue
    if [ "${1-}" = --list ]; then echo "$language"; continue; fi
    name=$(printf '%s' "$language" | tr - _)
    # Do not put the function in an OR list: that disables errexit inside it.
    (set -e; lint_"$name") >"$OUT/$language.txt" 2>&1
    status=$?
    if [ "$status" -ne 0 ]; then
        cat "$OUT/$language.txt"
        echo "lint: $language has findings"
        touch "$OUT/red"
    fi
    echo "lint: $language is done"
done
test ! -e "$OUT/red"
