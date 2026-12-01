# Release 0.1 checklist

Release 0.1.0 is ready for the owner. Nothing is published yet. Only the owner does the first publish.
This row keeps `publish = false`. It does not run a publish command or make a tag.

1. Remove `publish = false` from `Cargo.toml`.
2. Run `tools/gate.sh`. Check that its last line is `GATE GREEN`.
3. Run `cargo package --offline --locked --list`. Check the package file list.
4. Run `cargo publish --dry-run`. Check that it passes.
5. Run `cargo publish`.
6. Tag the release `v0.1.0` with `git tag v0.1.0`.

## Package file list

The list below is the output of `cargo package --offline --locked --list --allow-dirty`.

`tests/fixtures/` is in the package. `tools/` is in the package. The list also includes the
release checklist, validation report and worker notes. Cargo adds `.cargo_vcs_info.json` and
`Cargo.toml.orig` to the package.

```text
.cargo_vcs_info.json
.gitignore
AGENTS.md
CHANGELOG.md
CITATION.cff
CLAUDE.md
Cargo.lock
Cargo.toml
Cargo.toml.orig
LICENSE-APACHE
LICENSE-MIT
NOTICE
PLAN.md
PROVENANCE.md
README.md
deny.toml
docs/release-checklist-0.1.md
docs/validation-report.json
docs/worker-notes/demand-244093eff8ea44c2ad7890bbd182615a.md
examples/validation_report.rs
rust-toolchain.toml
spec/algebra.yaml
spec/barycentric.yaml
spec/calculus.yaml
spec/chebyshev_points.yaml
spec/eval_series.yaml
spec/from_fn.yaml
spec/from_fn_adaptive.yaml
spec/hessenberg_eigenvalues.yaml
spec/roots.yaml
spec/transform.yaml
src/adaptive.rs
src/algebra.rs
src/barycentric.rs
src/calculus.rs
src/clenshaw.rs
src/construct.rs
src/eigen.rs
src/error.rs
src/float.rs
src/interval.rs
src/lib.rs
src/points.rs
src/roots.rs
src/transform.rs
tests/adaptive.rs
tests/algebra.rs
tests/barycentric.rs
tests/calculus.rs
tests/clenshaw.rs
tests/common/mod.rs
tests/common/planned.rs
tests/common/seed.rs
tests/construct.rs
tests/eigen.rs
tests/fixtures/MANIFEST
tests/fixtures/adaptive.tsv
tests/fixtures/adaptive_f32.tsv
tests/fixtures/algebra.tsv
tests/fixtures/algebra_f32.tsv
tests/fixtures/calculus.tsv
tests/fixtures/calculus_f32.tsv
tests/fixtures/coeffs.tsv
tests/fixtures/coeffs_f32.tsv
tests/fixtures/eigen.tsv
tests/fixtures/eigen_f32.tsv
tests/fixtures/eval.tsv
tests/fixtures/eval_f32.tsv
tests/fixtures/interp.tsv
tests/fixtures/interp_f32.tsv
tests/fixtures/points.tsv
tests/fixtures/points_f32.tsv
tests/fixtures/roots.tsv
tests/fixtures/roots_f32.tsv
tests/fixtures.rs
tests/points.rs
tests/replay_guard.rs
tests/roots.rs
tests/transform.rs
tools/check_fixtures.py
tools/check_specs.py
tools/gate.sh
tools/oracle/README.md
tools/oracle/funcs.py
tools/oracle/gen_fixtures.py
```
