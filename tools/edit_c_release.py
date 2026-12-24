# Copyright (c) 2026 Kevin J. Rice
"""One-time edit of .github/workflows/c-release.yml for the extra archives."""

import re
from pathlib import Path

p = Path(".github/workflows/c-release.yml")
s = p.read_text()


def sub(old: str, new: str, count: int = 1) -> None:
    global s
    if old not in s:
        raise SystemExit(f"missing: {old[:60]}")
    s = s.replace(old, new, count)


s = re.sub(r"(            shared: \w+\n            static: \w+\n)", r"\1            level: baseline\n", s)
extra = "          - target: aarch64-pc-windows-msvc\n            os: windows-11-arm\n            shared: dll\n            static: lib\n            level: baseline\n"
for t, o, sh, st in (
    ("x86_64-unknown-linux-gnu", "ubuntu-24.04", "so", "a"),
    ("x86_64-pc-windows-msvc", "windows-2025", "dll", "lib"),
):
    for lv in ("x86-64-v3", "x86-64-v4"):
        extra += f"          - target: {t}\n            os: {o}\n            shared: {sh}\n            static: {st}\n            level: {lv}\n"
sub("    runs-on: ${{ matrix.os }}", extra + "    runs-on: ${{ matrix.os }}")
sub("      TARGET: ${{ matrix.target }}\n    steps:", "      TARGET: ${{ matrix.target }}\n      LEVEL: ${{ matrix.level }}\n    steps:")
sub(
    "      - name: Build the C libraries\n",
    """      - name: Check the processor level of the runner
        if: matrix.level != 'baseline'
        run: |
          mkdir -p target dist-notes
          rustc -O tests/c-archives/cpu.rs -o target/cpu
          if target/cpu "$LEVEL"; then
            echo "RUN_LEVEL=yes" >> "$GITHUB_ENV"
          elif [[ "$LEVEL" == x86-64-v4 ]]; then
            echo "RUN_LEVEL=no" >> "$GITHUB_ENV"
            echo "$TARGET $LEVEL: built and not run" > "dist-notes/$TARGET-$LEVEL.txt"
          else
            echo "ERROR: the runner has no $LEVEL" >&2
            exit 1
          fi
      - name: Make the baseline fixture results
        run: |
          mkdir -p target
          cargo run --release --locked --quiet -p ricemath-cheb-wasm --example fixture_results > target/fixture_results.tsv
      - name: Set the flags of the processor level
        if: matrix.level != 'baseline'
        run: echo 'RUSTFLAGS=-C target-cpu=${{ matrix.level }} -C target-feature=-fma' >> "$GITHUB_ENV"
      - name: Build the C libraries
""",
)
sub("-arch=x64 && cl", "-arch=$arch -host_arch=$arch && cl")
sub(
    '          $vswhere = "${env:ProgramFiles(x86)}',
    "          $arch = if ($env:TARGET -like 'aarch64*') { 'arm64' } else { 'x64' }\n"
    "          $component = if ($arch -eq 'arm64') { 'Microsoft.VisualStudio.Component.VC.Tools.ARM64' } else { 'Microsoft.VisualStudio.Component.VC.Tools.x86.x64' }\n"
    '          $vswhere = "${env:ProgramFiles(x86)}',
)
sub("-requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property", "-requires $component -property")
sub(
    'package="${LIB_CAPI_PACKAGE}-${version}-${TARGET}"\n',
    'package="${LIB_CAPI_PACKAGE}-${version}-${TARGET}"\n          if [[ "$LEVEL" != baseline ]]; then package="${package}-${LEVEL}"; fi\n',
)
sub(
    'if [[ "$TARGET" != x86_64-apple-darwin ]]; then\n            target/capi-smoke-static',
    'if [[ "$TARGET" != x86_64-apple-darwin && "${RUN_LEVEL:-yes}" == yes ]]; then\n            target/capi-smoke-static',
)
sub("        if: runner.os == 'Windows'\n", "        if: runner.os == 'Windows' && env.RUN_LEVEL != 'no'\n")
sub(
    "      - name: Pack with stable",
    """      - name: Replay the fixture results through the library of the archive
        if: env.RUN_LEVEL != 'no'
        run: |
          python -m pip install --quiet pytest
          mkdir -p python/pyrmathcheb/_lib
          cp "$PACKAGE/lib/$SHARED" python/pyrmathcheb/_lib/
          RICEMATH_CHEB_RESULTS="$PWD/target/fixture_results.tsv" python python/tests/test_replay.py
          rm -f "python/pyrmathcheb/_lib/$SHARED"
      - name: Pack with stable""",
)
sub(
    "          name: c-archive-${{ matrix.target }}\n          path: dist/*\n",
    "          name: c-archive-${{ matrix.target }}-${{ matrix.level }}\n          path: |\n            dist/*\n            dist-notes/*\n",
)
sub(
    "x86_64-pc-windows-msvc; do\n",
    "x86_64-pc-windows-msvc aarch64-pc-windows-msvc x86_64-unknown-linux-gnu-x86-64-v3 x86_64-unknown-linux-gnu-x86-64-v4 x86_64-pc-windows-msvc-x86-64-v3 x86_64-pc-windows-msvc-x86-64-v4; do\n",
)
sub(
    '          archives=(*.tar.gz *.zip)\n          test "${#archives[@]}" -eq 5\n          sha256sum *.tar.gz *.zip > SHA256SUMS.txt\n',
    """          archives=()
          for f in *.tar.gz *.zip; do
            if [ -f "$f" ]; then archives+=("$f"); fi
          done
          test "${#archives[@]}" -eq 10
          { echo 'Prebuilt C libraries. Verify the archives with SHA256SUMS.txt.'; cat *-built-and-not-run.txt *.note 2>/dev/null || true; } > ../release-notes.txt
          for n in *.txt; do
            case "$n" in SHA256SUMS.txt) ;; *) cat "$n" >> ../release-notes.txt ;; esac
          done
          sha256sum "${archives[@]}" > SHA256SUMS.txt
""",
)
sub("--notes 'Prebuilt C libraries. Verify the archives with SHA256SUMS.txt.'", "--notes-file release-notes.txt")
p.write_text(s)
