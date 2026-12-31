# AGENTS.md: rules for every agent and person working in this repository

`CLAUDE.md` points here. Read `PLAN.md` first (scope, design points C1 to C13, rows).

## 1. Sources (provenance)

1. Read only the sources in `PROVENANCE.md` (today: the mathematical definitions; mpmath, sympy and numpy
   for the oracle). To add a source: check its licence, then add a row to `PROVENANCE.md` first.
2. **Source denylist. Do not read, download, run or copy:** Numerical Recipes (any edition, book code or
   text), GSL and any other GPL or LGPL code, ACM TOMS code (its licence does not permit a derived work
   here), EISPACK and LAPACK source (for the eigenvalue row: write the QR step from the mathematics). chebfun
   and chebpy (BSD-3-Clause) are allowed by licence but are not installed and were not read; a row does not
   download them.
3. Owner decision of 2026-12-25. Use only public academic papers, government publications, and open source works whose licence fits MIT OR Apache-2.0. Do not read or use a paid standard (ISO, IEC, ASTM and others), a draft or a copy of one, or code with a licence that conflicts with MIT or Apache-2.0. Trace each formula and number to a source that was read; a number from memory is not a source. A free paper gives us the formula, not the right to copy its text, tables or figures.
4. No upstream code is ported. Write the Rust code new from the mathematical definition in the spec. mpmath,
   sympy and numpy are reference value sources only.
5. Dependencies of the library: `libm` and the checked shared number crate in
   `vendor/generated/num-core/` (Cargo alias `num_core`). No other dependency, no dev-dependency
   and no other ricemath crate without the owner's approval. Tests may call `libm`.
6. Code and comments name no build box, no person other than the copyright holder and the authors of
   cited sources, and no development branch.

## 2. Fixture rule

1. Fixtures (`tests/fixtures/`) are made by `tools/oracle/gen_fixtures.py` from the definitions in
   `tools/oracle/funcs.py`. Never type a fixture value.
2. Rows may not change `tests/fixtures/`, `tools/` or `tests/common/`. If a fixture looks wrong, or a
   tolerance cannot be met with a correct method, stop and report it in the commit message as `PLAN.md`
   ("Fixture rule for the rows") says. Do not "fix" the fixture to make a test pass.
3. `tests/fixtures/MANIFEST` holds the sha256 of each fixture file and of the generator sources.
   `tools/check_fixtures.py` (standard library, in the gate) finds a hand edit.
4. A validation route must not call the code under test. Route O (mpmath at 60 digits) and the second
   calculation of the generator (route S: sympy exact rationals, closed forms) share no code with the crate;
   route X is numpy in float64, a coarse check. Route P is defined in the helpers of `tests/common/` and in
   the test files.
5. The fixture header names the generator, its version, the Python, mpmath, numpy and sympy versions, the
   date and the precision. The tolerance of each row is in the row; the rules are in the header and in the
   helper docs of `tests/common/`, not in a function test.
6. The generator needs mpmath, numpy and sympy. The gate does not run it and needs none of them.

## 3. One file set per row

1. A function row edits only its own module file (`src/<module>.rs`), creates its own test file
   (`tests/<name>.rs`) and edits its own spec file (`spec/<name>.yaml`). It adds nothing to `src/lib.rs`,
   `src/float.rs`, `src/error.rs`, `src/interval.rs`, `src/points.rs`, `src/clenshaw.rs`,
   `src/transform.rs`, `tests/common/`, `tools/`, `README.md`, `PLAN.md` or `Cargo.toml`. It may call the
   crate-internal helpers of those files. Exception: a row with the key tail `C-LIBRARY-*` or `WASM-*` is not a function row: it edits exactly the file set that its text names (also `Cargo.toml`, `Cargo.lock`, `tools/gate.sh`, `README.md`, `CHANGELOG.md`, `PLAN.md`), and never `tests/fixtures/`, `tests/common/` or another file of `tools/`.
2. The stub module doc gives the signatures to write. Keep them exactly.
3. When the routines of a spec exist, set `status: implemented` in it. `tools/check_specs.py` checks this.
4. A row adds at most 800 lines outside `tests/fixtures/` and at most 3 new files. No `unsafe`, no new
   `allow` of a lint, no `todo!()`, no `unimplemented!()`, no allocation in `src/`. Exception: the crates `capi/` (the C library) and `wasm/` (the WebAssembly module) use `unsafe` only at the C boundary or the WebAssembly boundary, each time with a `// SAFETY:` comment; the core crate keeps `unsafe_code = "forbid"`.
5. A row puts each new file in a folder (`src/`, `tests/`, `spec/`, `docs/`, `examples/`). A new file in
   the repository root is not saved by the factory. Every root file of release 0.1 is in the seed.
6. A file that `tools/gate.sh` compares (for example `docs/validation-report.json`) is committed by the
   row that makes it.
7. Start with the failing test. A new test must fail without the code of its row.
8. No new dependency and no dev-dependency. No change of `Cargo.toml` or `Cargo.lock` except by the
   release row.

## 4. Citation rule

1. A citation has a source, a locator and a `read` value: `direct` (the author of the spec read it), `via`
   (taken from another source, named in `via`) or `none` (no source text was read).
2. Never write an equation number, page, section, DOI or locator that you did not read. A missing locator is
   written `missing`. The books and papers of the seed specs (Trefethen ATAP, Mason and Handscomb,
   Clenshaw, Berrut and Trefethen, Higham, Good, Francis, Golub and Van Loan, Aurentz and Trefethen) were not
   read (`read: none`); the seed formulas are written from the definitions of the Chebyshev polynomials.

## 5. Quality rules

1. Rust API Guidelines, `rustfmt`, `clippy` with warnings as errors, standard names and layout.
2. The crate is `no_std` without the default feature `std`. It allocates nothing. All transcendental math
   goes through `libm` (through the `Float` trait), so results are bit-identical on every platform.
3. Every public routine has a spec in `spec/` with the routes O, X and P, all three tested through
   `tests/common/` or the test file of the row.
4. `tools/gate.sh` must end with the line `GATE GREEN` before you hand work in. It runs cargo `--offline
   --locked` and needs only cargo and python3 (standard library).
5. Keep builds small and CPU-limited: `nice -n 10`, `-j 2` (the gate does this). Run no other project's
   tests.
6. Do not publish, push, or create remote repositories. The owner does the first publish.
7. Write prose in ASD-STE100 Simplified Technical English: short sentences, active voice, one word for one
   thing.
8. The Perl dist `perl/` (Math::RiceMath::Cheb) binds the C library with FFI::Platypus (its only runtime dependency; tests use Test2::V0); Perl rows edit only `perl/` (the document row also `docs/perl.md` and `README.md`), add at most 6 new files, keep the Perl steps of `tools/gate.sh` green, and write a lint exception only as `## no critic (Policy::Name) -- reason`.

8. The Go module `go/` ports the public API with the Go standard library only (no `require`, no `go.sum`); Go rows edit only `go/` (the document row also `docs/go.md` and `README.md`), may add up to 6 new files, keep the Go steps of `tools/gate.sh` green, write a lint exception only as `//nolint:<linter> // reason`, and write `T(x*y) + z` where a product feeds a sum.
9. The Java package `java/` uses the Foreign Function and Memory API over the C library (no JNI, no third-party package); Java rows edit only `java/`, `tools/gate.sh` and their page files, keep the Java step of `tools/gate.sh` green (`javac -Xlint:all -Werror`, plain test programs, `javadoc -Xdoclint:all`), and add at most 30 new files.

9. The MATLAB/Octave functions (`ricemath.cheb`) call the C library through one MEX gateway; `tools/matlab/gen_mex.py` writes `matlab/generated/` (never edit it by hand; a row that changes the C header reruns it); MATLAB rows edit only `matlab/` and that generator (the document row also `docs/matlab.md` and `README.md`), add at most 6 new files, keep the MATLAB steps of `tools/gate.sh` green, and write a lint exception only as `%| pragma Justify(mh_metric, "<metric>", "<reason>");` or `% mh:ignore_style -- <reason>`.

10. The Excel add-in `excel/` holds Office.js custom functions over the wasm wrapper (erasable TypeScript, no runtime dependency, namespace `CHEB`); Excel rows edit only `excel/` (the document row also `docs/excel.md` and `README.md`), add at most 6 new files, keep every file prettier clean and the Excel steps of `tools/gate.sh` green, never run `npm install` in the gate, and write a lint exception only as `// eslint-disable-next-line <rule> -- <reason>`.

11. The XLL `excel-xll/` is C over the static library of `capi/` with its own Excel C API declarations (`excel-xll/src/xll_abi.h`); never add, read or copy a Microsoft SDK file; XLL rows edit only `excel-xll/` (the document row also `docs/excel-xll.md` and `README.md`), add at most 6 new files, keep the XLL steps of `tools/gate.sh` green, and write a lint exception only as `// NOLINT(<check>): <reason>` or `// cppcheck-suppress <id> ; <reason>`.

12. The Ada crate `ada/` (`ricemath_cheb`, Ada 2022, generic over `type Real is digits <>`) returns an error as a value, not an exception; Ada rows edit only `ada/` (the document row also `docs/ada.md` and `README.md`), never `tools/gate.sh` (the first Ada row wrote every Ada step), add at most 6 new files, keep the Ada steps of `tools/gate.sh` green, and write a lint exception only as `pragma Annotate (GNATcheck, Exempt_On, "<rule>", "<reason>")` or `pragma Warnings (Off, "<text>", Reason => "<reason>")`. A unit with float arithmetic uses `SPARK_Mode => Off` with a one-line reason.
13. The folders `kotlin/`, `php/`, `swift/` and `vb/` each hold a package in preparation, its tests, its page and its own `gate.sh` (`tools/gate.sh` runs it when it exists). A task of one language changes only its folder and its generator in `tools/`.

## 6. Bibliography rule

A new public function comes with its entry in `docs/bibliography/functions.toml` and its method section in
`docs/methods/<module>.md`. Run `python3 -I tools/bibliography.py --write`, then `--check` (the gate runs it).
Write "the formula is published in ...". Never write that a paper makes a work public domain. A function whose
only named source is a paid standard stays in the gap list with the reason "only a paid standard; closed by
the owner's decision of 2026-12-25". The form is in `docs/bibliography/README.md`.

## 7. Where things are

| Path | Content |
|---|---|
| `PLAN.md` | Scope, design points, rows, later work |
| `src/float.rs`, `src/error.rs`, `src/interval.rs` | The shared API (seed; rows do not edit) |
| `src/points.rs`, `src/clenshaw.rs`, `src/transform.rs` | Points, Clenshaw sums, transforms (seed; rows call them) |
| `src/<module>.rs` | One module per row; the stub doc names its row, signatures and method |
| `tests/common/` | Fixture reader and replay helpers (seed; rows do not edit) |
| `tests/fixtures/` | Generated reference values and their MANIFEST |
| `tools/oracle/` | The test functions (mpmath, numpy) and the fixture generator |
| `spec/` | One spec per routine group |
| `docs/` | Generated reports (made by rows) |

## C library error details

All 42 numeric C functions take `detail` last; null is allowed.
`status_name`, `error_kind`, `error_kind_name`, and `version` have no detail argument.
Keep errors as `Fault`; `finish` writes the whole detail struct on every outcome, all zero on success.
Write results first, catch a panic, then write detail once at the end without reading it.
The code selects the C argument; `field` keeps the core name, such as `b` for `interval`.
Use one disjoint struct per call in progress, including each nested callback call.
Store no error state.

## One file for each writer

Many tasks run side by side, and two tasks never write the same file. The folder NAME.d/ makes the file NAME.EXT:
`python3 -I tools/parts.py --write` joins `_frame.EXT` and the parts. Run it before you read a joined file or run a tool alone.
Never commit a joined file and never change a `_frame` file: write your own part. WRITER is the name of your module or language;
a later task for the same module uses the last part of its own task name. A part that says the same key as the frame replaces it.

| For | Your file |
|---|---|
| a source that was read | `PROVENANCE.d/WRITER.KEY.md` (one table row) and `docs/bibliography/works.d/WRITER.KEY.toml` |
| a remark on the sources | `PROVENANCE.d/WRITER.md` |
| the change log | `CHANGELOG.d/WRITER.md` (lines that start with `- `) |
| the register of the functions | `docs/bibliography/functions.d/WRITER.toml` |
| a function with no source | `docs/missing-citations.d/WRITER.txt` (`name<TAB>reason`; `-name` removes a line of another file) |
| lint exceptions | `tools/lint/baseline.d/WRITER.txt` (`PATH COUNT`; `-PATH` removes a line) |
| a gate step | `tools/gate.d/NN-WRITER.sh` |
| the rules of a language folder | `AGENTS.md` in that folder |
| the functions a language does not have yet | `tools/language_gaps/LANGUAGE.txt` |

`tools/language_gaps/LANGUAGE.txt`: change only the file of your language, with
`python3 -I tools/check_language_functions.py --write`.
After a merge conflict in `tools/language_gaps.txt` or in this folder: take the version of the base
(when the base does not have the file, `git rm` it), then run the same command.
Never join both sides: this brings back lines of finished functions.

A function cites only works of its own WRITER, of `seed` or of the frame. When another module has the source already, write your
own file with the same KEY; the join keeps one. src/lib.rs, Cargo.toml, Cargo.lock, README.md, the pages in docs/ and this file have no part: only a
task whose text names the file changes it, and two such tasks never run at the same time. A task for a new module needs a task
before it that adds the empty module to src/lib.rs.
After a merge of the base that stops in a joined file or in a `_frame` file: take the side of the base (a joined file is not in
git), and put the lines that your branch added into your own part. In src/MODULE.rs of your module take the side of your branch.

## Number forms

Each public function with real numbers has the forms `name` (`f64`), `name_f32`, `name_u` (measured numbers) and `name_ratio`
(integers of 32 and 64 bits and exact ratios). `tools/gen_number_forms.py --write MODULE` writes `name_f32` and `name_ratio` to
src/generated/ and the list to docs/number-forms/MODULE.tsv. Edit only the columns formula, example and reason of that list. Never
edit a generated file. When you change a public function, run `--write` for its module, then `--join` when
docs/number-forms.tsv exists.
