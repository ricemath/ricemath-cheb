# Contributing

The Go code is a port. Its behaviour comes from the Rust crate and from `spec/` of this repository. A change starts there.

## Test

- In `go/`, run `go test ./...`.
- In the repository root, run `tools/gate.sh` for everything. The last line must be `GATE GREEN`.

## Format and lint

The gate runs `gofumpt`, `goimports`, `go vet`, `staticcheck`, and `golangci-lint`. The lint rules are in `.golangci.yml`. The Go code keeps the standard library only: no `require` line and no `go.sum`.

## Fixtures

The files in `testdata/fixtures` are copies of `tests/fixtures`. The gate checks this. Do not edit them by hand.

## Problems

Report problems at https://github.com/ricemath/ricemath-cheb/issues.
