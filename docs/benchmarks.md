# Benchmarks: batch calls and where SIMD may help

This page says which functions have a batch call, and for each one if it is a candidate for a
SIMD kernel. No speed is written here: this task measured none. No SIMD kernel exists yet.

## The choice

A user of a table calls a plain `f64` function for each row. Two functions take one scalar for
each row and give one `f64`. They have a batch call in Rust (`ricemath_cheb::batch`), in the C
library and in the Python package. Python accepts one-dimensional native double buffers,
including read-only input buffers and strided buffers. The output buffer must be writable.
The wrapper copies buffers to disjoint C storage and writes results before it raises an error.
The error has the first invalid row in `index`. Length errors leave the output unchanged.

| function | batch call | SIMD candidate | reason |
| --- | --- | --- | --- |
| `eval_series` | `eval_series_batch` | yes | The Clenshaw step is a fixed sequence of multiply, add and subtract for each point, with the same number of steps for each point. The points do not depend on each other. |
| `eval_series_on` | `eval_series_on_batch` | yes | The same step, after a map of `t` to `[-1, 1]` that is a subtract, a multiply and a divide or multiply. |

A SIMD kernel must keep the bits of the plain function: no fused multiply-add, and the same
order of operations in each lane.

## Functions with no batch call

- `barycentric_eval` and `barycentric_eval_first`: each point is a sum over the array of
  values, with a branch when the point is a node. A batch call is possible later. The sum over
  the array is a SIMD candidate only if its order stays the same for each point, so no decision
  is made here.
- `coeffs_to_values`, `values_to_coeffs` and the other transforms: they work on whole arrays
  already and they use `cos`, so they are not candidates.
- `chebyshev_points_first` and `chebyshev_points_second`: they use `cos` and `sin`, so they are
  not candidates.
- `roots`, `hessenberg_eigenvalues`, `from_fn_adaptive`, `minimax`: whole-array algorithms with
  branches and iteration; not batch functions.

## Status of the batch calls in other languages

The other language folders do not have the batch calls yet. They are in
`tools/language_gaps/` (and in the `not-in-this-package.tsv` files of the Kotlin, PHP and Swift
packages). Rust, C and Python provide both calls.
