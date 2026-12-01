# Platforms

## Release CI: how to run

The `release-ci` workflow runs only on a pushed version tag that matches `v*`
or on a start by hand. It does not run on a branch push or a pull request.
To start it by hand, use the Actions page or run:

```sh
gh workflow run release-ci.yml --ref <branch>
```

The workflow has these jobs:

| Job | Runners | Checks |
|---|---|---|
| `gate` | `ubuntu-latest` | Run `tools/gate.sh` and check that its last line is `GATE GREEN`. |
| `native` | `macos-latest` (Apple arm64), `windows-latest` (x86_64 MSVC), `ubuntu-24.04-arm` (Linux aarch64) | Run the workspace release tests. Build the C library and run the C smoke test when `capi/tests/smoke.c` exists. |
| `emulated` | `ubuntu-latest` | Use cross-rs with QEMU to run the root crate tests and fixture replay for big-endian s390x (`s390x-unknown-linux-gnu`) and riscv64 (`riscv64gc-unknown-linux-gnu`). |

The gate job installs Rust with clippy, rustfmt, the `thumbv7em-none-eabihf`
and `wasm32-unknown-unknown` targets, and Node.js 22. Optional checks use the
gate's `SKIPPED` path when a tool is not present.

Runner minutes for macOS, Windows, and arm runners count against the account
in a private repository.

The result table of each run is added to this page by hand after the run.
