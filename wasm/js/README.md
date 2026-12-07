# @ricemath/cheb

JavaScript wrapper of the ricemath-cheb WebAssembly module: Chebyshev points, series, interpolation,
quadrature and roots. The package contains the module file `cheb.wasm`. The wrapper computes no number;
every number comes from the module. Node 22 or later, or a browser.

## Install

```sh
npm install @ricemath/cheb
```

## Example (Node)

```js
import { load } from "@ricemath/cheb";

// With no argument, load() reads cheb.wasm from the package folder.
const cheb = await load();
console.log(cheb.version);
console.log(cheb.f64.evalSeries([1, 2, 3], 1)); // 6
const coeffs = cheb.f64.fromFn(Math.exp, -1, 1, 16);
console.log(cheb.f64.definiteIntegral(-1, 1, coeffs));
```

`load(bytes)` also accepts an `ArrayBuffer`, a typed array or a `WebAssembly.Module` that you built.

## Documentation

See [docs/wasm.md](https://github.com/ricemath/ricemath-cheb-rust/blob/main/docs/wasm.md).

## Licence

MIT OR Apache-2.0, at your option. See `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE`.
