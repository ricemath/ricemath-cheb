#!/usr/bin/env bash
# Build the WebAssembly module and put the npm package files into wasm/js/.
# Output: wasm/js/cheb.wasm, wasm/js/LICENSE-MIT, wasm/js/LICENSE-APACHE, wasm/js/NOTICE (all git-ignored).
# Extra cargo flags (for example --offline --locked) come from CARGO_BUILD_FLAGS.
set -euo pipefail
cd "$(dirname "$0")/.."
# shellcheck disable=SC2086 # CARGO_BUILD_FLAGS is a list of flags
cargo build --release --target wasm32-unknown-unknown --manifest-path wasm/Cargo.toml ${CARGO_BUILD_FLAGS:-}
target_dir=$(cargo metadata --format-version 1 --no-deps --offline --manifest-path wasm/Cargo.toml |
  node -e 'let s = ""; process.stdin.on("data", (d) => (s += d)).on("end", () => console.log(JSON.parse(s).target_directory));')
cp "$target_dir/wasm32-unknown-unknown/release/ricemath_cheb_wasm.wasm" wasm/js/cheb.wasm
cp LICENSE-MIT LICENSE-APACHE NOTICE wasm/js/
echo "build-npm: wasm/js/cheb.wasm LICENSE-MIT LICENSE-APACHE NOTICE"
