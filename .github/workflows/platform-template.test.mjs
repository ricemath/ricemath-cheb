import assert from 'node:assert/strict';
import { readFileSync, readdirSync } from 'node:fs';
import { test } from 'node:test';

const read = (name) => readFileSync(new URL(name, import.meta.url), 'utf8');

test('Given local workflows, when checked, then actions are pinned and runners are supported', () => {
  for (const name of readdirSync(new URL('.', import.meta.url)).filter((name) => /\.ya?ml$/.test(name))) {
    const text = read(name);
    assert.doesNotMatch(text, /macos-1[34]|-march=native|target-cpu=native/, name);
    for (const line of text.split('\n').filter((line) => /^\s*(?:-\s*)?uses:/.test(line))) {
      assert.doesNotMatch(line, /\.github\/workflows\//, name);
      assert.match(line, /@[a-f0-9]{40}(?:\s|$)/, name);
    }
  }
});

test('Given the platform template, when adapted, then all three workflows use this library', () => {
  for (const name of ['release-ci.yml', 'wheels.yml', 'c-release.yml']) {
    const text = read(name);
    assert.match(text, /LIB_CAPI_PACKAGE: ricemath-cheb-capi/);
    assert.match(text, /GIT_CONFIG_VALUE_1: lf/);
    assert.doesNotMatch(text, /ricemath.roots|pyrmathroots|catalog/);
  }
  const release = read('release-ci.yml');
  for (const job of ['native', 'musl', 'emulated']) assert.ok(release.includes(`\n  ${job}:`));
  for (const runner of ['macos-15-intel', 'macos-15', 'windows-11-arm']) assert.ok(release.includes(runner));
  const archives = read('c-release.yml');
  assert.match(archives, /LIB_HEADER: ricemath_cheb.h/);
  assert.match(archives, /LIB_CAPI_FILE: ricemath_cheb_capi/);
});

test('Given built wheels, when tested, then both replay routes use the cheb fixtures', () => {
  const whole = read('wheels.yml');
  // The jobs sdist and freethreaded come after the job wheels; their artifacts are named extra-.
  const text = whole.split('\n  # The source package')[0];
  assert.match(whole, /\n {2}sdist:/);
  assert.match(whole, /\n {2}freethreaded:/);
  assert.match(whole, /name: extra-sdist/);
  assert.match(whole, /name: extra-freethreaded-/);
  assert.equal((text.match(/python\/tests\/test_replay.py/g) ?? []).length, 2);
  assert.equal((text.match(/PYRMATHCHEB_REQUIRE_PYO3=1/g) ?? []).length, 2);
  assert.equal((text.match(/--example "\$LIB_REPLAY_EXAMPLE"/g) ?? []).length, 2);
  assert.match(text, /LIB_REPLAY_EXAMPLE: fixture_results/);
  assert.match(text, /RICEMATH_CHEB_RESULTS=/);
  for (const image of ['manylinux2014_i686', 'musllinux_1_2_aarch64', 'windows-11-arm']) assert.ok(text.includes(image));
  assert.match(whole, /url: https:\/\/pypi.org\/p\/pyrmathcheb/);
});


test('Given the pinned source copies, when adapted, then platform jobs and wheel matrices stay intact', () => {
  const source = (name) => read(`../../docs/sources/ci-template/${name}`);
  const adapt = (text) => text.replaceAll('ricemath-roots', 'ricemath-cheb')
    .replaceAll('ricemath_roots', 'ricemath_cheb')
    .replaceAll('pyrmathroots', 'pyrmathcheb')
    .replaceAll('LIB_REPLAY_EXAMPLE: catalog_results', 'LIB_REPLAY_EXAMPLE: fixture_results')
    // C tests load the shared library, so build it before the workspace test command.
    .replaceAll('      - name: Test the other crates of the workspace\n        run: cargo test --release --locked --workspace --exclude "$LIB_CRATE" --lib --test callbacks --test more_series --test mutants_1_check --test remez --test replay --test threads --test uncertainty\n      - name: Build the C library\n', '      - name: Build the C library\n        if: hashFiles(\'capi/tests/smoke.c\') != \'\'\n        run: cargo build --release --locked -p "$LIB_CAPI_PACKAGE"\n      - name: Test the other crates of the workspace\n')
    .replaceAll('              cargo test --release --locked --workspace --exclude "$LIB_CRATE" --lib --test callbacks --test more_series --test mutants_1_check --test remez --test replay --test threads --test uncertainty\n              cargo build --release --locked -p "$LIB_CAPI_PACKAGE"', '              cargo build --release --locked -p "$LIB_CAPI_PACKAGE"\n              cargo test --release --locked --workspace --exclude "$LIB_CRATE" --lib --test callbacks --test more_series --test mutants_1_check --test remez --test replay --test threads --test uncertainty');
  assert.equal(read('release-ci.yml'), adapt(source('release-ci.yml')), 'release-ci.yml');
  // The C archive workflow differs from the copy only by the pkg-config step, the proof rights, the parts list and the build proofs.
  const once = (text, from, to) => {
    assert.equal(text.split(from).length, 2, from);
    return text.replace(from, () => to);
  };
  const sbom = 'dist/ricemath-cheb-capi.cdx.json';
  const attest = '        uses: actions/attest@1e69f48acb82d1966a394da916b4c1698aa569d6 # v4.2.2\n';
  const proof = (title, more) => `      - name: ${title}\n        if: \${{ !github.event.repository.private }}\n${attest}        with:\n          subject-path: "dist/*.*"\n${more}`;
  const attach = '      - name: Attach the verified archives to the tag release\n';
  let archives = adapt(source('c-release.yml'));
  archives = once(archives, '      - name: Compile and link the staged Unix libraries\n',
    "      - name: Write the pkg-config file\n        if: runner.os != 'Windows'\n        run: python3 -I tools/c_pkg_config.py \"$PACKAGE\" \"$LIB_CAPI_FILE\"\n      - name: Compile and link the staged Unix libraries\n");
  archives = once(archives, attach, `      - name: Parts list\n        run: python3 -I tools/make_sbom.py ricemath-cheb-capi ${sbom}\n${proof('Build proof', '')}${proof('Proof of the parts list', `          sbom-path: ${sbom}\n`)}${attach}`);
  archives = once(archives, 'dist/SHA256SUMS.txt --clobber', `dist/SHA256SUMS.txt ${sbom} --clobber`);
  archives = once(archives, '      contents: write\n', '      contents: write\n      id-token: write\n      attestations: write\n');
  assert.equal(read('c-release.yml'), archives, 'c-release.yml');
  const matrix = (text) => text.split('      matrix:')[1].split('    steps:')[0];
  assert.equal(matrix(read('wheels.yml')), matrix(source('wheels.yml')));
  const wheels = read('wheels.yml');
  assert.match(wheels, /RUSTUP_TOOLCHAIN=stable/);
  assert.match(wheels, /RUSTUP_TOOLCHAIN: stable/);
  assert.equal((wheels.match(/-m maturin build --release --locked --out ../g) ?? []).length, 2);
});
