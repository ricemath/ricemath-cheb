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
    .replaceAll('LIB_REPLAY_EXAMPLE: catalog_results', 'LIB_REPLAY_EXAMPLE: fixture_results');
  for (const name of ['release-ci.yml', 'c-release.yml']) assert.equal(read(name), adapt(source(name)), name);
  const matrix = (text) => text.split('      matrix:')[1].split('    steps:')[0];
  assert.equal(matrix(read('wheels.yml')), matrix(source('wheels.yml')));
  const wheels = read('wheels.yml');
  assert.match(wheels, /RUSTUP_TOOLCHAIN=stable/);
  assert.match(wheels, /RUSTUP_TOOLCHAIN: stable/);
  assert.equal((wheels.match(/-m maturin build --release --locked --out ../g) ?? []).length, 2);
});
