# Fast transforms: integration measurements

Measured on 2026-12-22. These results describe one local run. They do not set
an automatic dispatch rule. The numeric functions are unchanged by this row.

## Method

Run from the repository root:

```sh
nice -n 10 cargo run --offline --locked -j 2 --release --example fast_transform_report
```

The run used Rust 1.100.1, libm 0.2.16, x86_64 Linux, and an Intel Xeon
E5-2699 v4 at its stated 2.20 GHz frequency. No CPU affinity or frequency lock
was set. Other host work can affect time. These are Rust f64 timings; Go and
f32 timings were not measured.

The example warms each routine once. It then measures five batches, each at
least 2 ms long, and reports the median time per call. Each call includes the
routine's input checks. Allocation, input generation, and scratch sizing are
outside the timed calls. The input and output pass through `black_box`.
All four routines use the same deterministic input in [-0.5, 0.5].

The input generator starts at state 17. It uses unsigned 64-bit wraparound:
`state = state * 6364136223846793005 + 1`. Each sample is the high 32 bits,
divided by `u32::MAX`, minus 0.5. f32 inputs round this value to f32. This is a
test input stream, with no claim about statistical quality.

## Measured crossover

At **n = 256**, all four fast forms first beat the direct forms on this
sample grid. They also beat them at every larger sampled length through 4097.
The observed crossovers differ by routine:

| Routine | First faster sample | Previous slower sample |
|---|---:|---:|
| First-kind values to coefficients | 8 | none sampled |
| Second-kind values to coefficients | 32 | 16 |
| First-kind coefficients to values | 32 | 16 |
| Second-kind coefficients to values | 256 | 128 |

These are sampled crossover lengths, not exact thresholds for every integer
length or every processor. A repeat run put the first-kind inverse crossover
at 64 instead of 32. The second-kind inverse speedup at 256 was only 1.02 in
that repeat, compared with 1.54 in the table below. Use **512** as a more
conservative starting point for a local comparison of all four routines.

FFT cost depends on the extension length. First-kind transforms extend to
`2n`; second-kind transforms extend to `2(n-1)`. A power of two uses radix two.
Other lengths use Bluestein convolution. Thus there is no single smooth timing
curve. The 4096 and 4097 rows show this change. The direct routines stop at
4097, so there is no direct timing above that length.

## Error growth and bounds

The round trip starts with random coefficients, converts them to values,
then converts those values back to coefficients. The tables give the largest
absolute coefficient error and its root mean square (RMS). Both node kinds
and both number types run at each sampled length through `2^20`.
This is a round-trip check. It is not an independent oracle for either leg.
The existing generated fixtures check each leg separately against route O.

At `2^20`, maximum f64 errors were `2.054e-15` for first-kind nodes and
`6.661e-15` for second-kind nodes. Maximum f32 errors were `1.729e-6` and
`3.338e-6`. Growth is small and is not monotonic on this sample grid.
These measurements are not worst-case bounds for arbitrary coefficient scales.
The f64 regression tests keep their absolute round-trip bound of `2e-10` for
coefficients in [-0.5, 0.5]. The report also checks a `1e-5` f32 bound for this
input stream.

For each length 1 through 200 and length 4097, direct comparison tests cover
all four forms. The f64 absolute bounds are `2e-11` for coefficients and
`2e-7` for values. The f32 bounds are `1e-4` for coefficients and
`256 eps n max_abs_input sqrt(n)` for values. See `spec/transform.yaml`.
These test tolerances account for error in the direct calculation as well.

## Limits and uncertainty

The FFT forms accept lengths 1 through `FAST_MAX_LEN = 2^24` in Rust and
`FastMaxLen = 2^24` in Go. The caller supplies disjoint input, output, and
scratch slices. `fast_work_len` / `FastWorkLen` gives the scalar scratch count.
The core allocates no memory. Tests check the upper limit by scratch sizing
and reject an oversized input. This report does not run a `2^24` transform.

The `_u` forms cover the second-kind direct transforms and series evaluation.
They retain the direct length limit of 4097. They assume independent errors
and sum the squared kernel weights times input variances. Their value outputs
have the same bits as the direct forms. A standard deviation may be one value
for all inputs or one value per input. Negative or non-finite entries and a
wrong length return an error named `std_dev`. `amplitude_phase` also returns
amplitude and phase uncertainties. It rejects amplitude no greater than its
standard deviation. The uncertainty forms do not use the FFT.

## Regression evidence

- `tests/fast_transform.rs`: `fast_fixtures`, `fast_direct_agreement`,
  `fast_f32_direct_agreement`, `fast_large_round_trip_first`, and
  `fast_large_round_trip_second` check the numeric results.
- `tests/uncertainty.rs`: `variances_match_direct_sum_and_values_keep_bits`,
  `eval_series_variance_matches_direct_sum`, and `invalid_std_dev_names_std_dev`
  check sums of squares, equal bits, and input errors.
- `go/construct_test.go`: `TestEveryRustFunctionHasAGoFunction` includes
  `uncertainty.rs` and all 43 public numeric functions.
- `go/docs_test.go`: `TestDocsGoNamesEveryFunction` checks all 43 Go names.

The tables below are output from the example. Timings can change on a new run.
The example has no dependency beyond the crate and its existing libm dependency.

## Timing samples

| n | routine | direct us | fast us | direct / fast |
|---:|---|---:|---:|---:|
| 8 | second to coefficients | 2.733 | 7.520 | 0.36 |
| 8 | first to coefficients | 2.823 | 1.369 | 2.06 |
| 8 | second to values | 0.580 | 7.596 | 0.08 |
| 8 | first to values | 1.064 | 1.346 | 0.79 |
| 16 | second to coefficients | 11.130 | 15.474 | 0.72 |
| 16 | first to coefficients | 11.330 | 3.923 | 2.89 |
| 16 | second to values | 1.013 | 8.400 | 0.12 |
| 16 | first to values | 1.057 | 1.383 | 0.76 |
| 32 | second to coefficients | 28.088 | 18.033 | 1.56 |
| 32 | first to coefficients | 27.206 | 2.843 | 9.57 |
| 32 | second to values | 3.999 | 18.232 | 0.22 |
| 32 | first to values | 3.956 | 2.776 | 1.43 |
| 64 | second to coefficients | 114.141 | 38.801 | 2.94 |
| 64 | first to coefficients | 114.920 | 5.823 | 19.74 |
| 64 | second to values | 16.143 | 38.801 | 0.42 |
| 64 | first to values | 15.987 | 5.743 | 2.78 |
| 128 | second to coefficients | 455.260 | 83.148 | 5.48 |
| 128 | first to coefficients | 445.520 | 12.321 | 36.16 |
| 128 | second to values | 66.209 | 83.407 | 0.79 |
| 128 | first to values | 65.760 | 12.202 | 5.39 |
| 256 | second to coefficients | 1767.629 | 180.343 | 9.80 |
| 256 | first to coefficients | 1847.769 | 32.436 | 56.97 |
| 256 | second to values | 278.475 | 180.779 | 1.54 |
| 256 | first to values | 267.069 | 30.402 | 8.78 |
| 512 | second to coefficients | 7817.458 | 446.944 | 17.49 |
| 512 | first to coefficients | 7733.911 | 59.249 | 130.53 |
| 512 | second to values | 1094.366 | 447.935 | 2.44 |
| 512 | first to values | 1078.371 | 66.893 | 16.12 |
| 1024 | second to coefficients | 26813.778 | 658.788 | 40.70 |
| 1024 | first to coefficients | 28558.559 | 94.544 | 302.07 |
| 1024 | second to values | 3395.047 | 656.411 | 5.17 |
| 1024 | first to values | 3397.353 | 93.531 | 36.32 |
| 2048 | second to coefficients | 91429.350 | 1448.865 | 63.10 |
| 2048 | first to coefficients | 85885.794 | 209.829 | 409.31 |
| 2048 | second to values | 13637.826 | 1415.200 | 9.64 |
| 2048 | first to values | 13612.228 | 204.964 | 66.41 |
| 4096 | second to coefficients | 383657.298 | 2961.735 | 129.54 |
| 4096 | first to coefficients | 354866.859 | 481.628 | 736.81 |
| 4096 | second to values | 55342.331 | 3462.106 | 15.99 |
| 4096 | first to values | 55656.217 | 444.519 | 125.21 |
| 4097 | second to coefficients | 361849.741 | 369.646 | 978.91 |
| 4097 | first to coefficients | 368011.843 | 5605.866 | 65.65 |
| 4097 | second to values | 54897.989 | 381.507 | 143.90 |
| 4097 | first to values | 54694.796 | 6171.294 | 8.86 |

## Round-trip samples

| n | type | nodes | max absolute error | RMS error |
|---:|---|---|---:|---:|
| 16 | f64 | first | 1.665335e-16 | 1.052121e-16 |
| 16 | f64 | second | 6.661338e-16 | 3.101009e-16 |
| 256 | f64 | first | 5.551115e-16 | 1.820934e-16 |
| 256 | f64 | second | 1.276756e-15 | 4.525805e-16 |
| 4096 | f64 | first | 7.771561e-16 | 1.924014e-16 |
| 4096 | f64 | second | 2.664535e-15 | 5.955673e-16 |
| 65536 | f64 | first | 2.220446e-15 | 6.192965e-16 |
| 65536 | f64 | second | 4.996004e-15 | 1.260441e-15 |
| 262144 | f64 | first | 2.331468e-15 | 6.145880e-16 |
| 262144 | f64 | second | 5.162537e-15 | 1.235765e-15 |
| 1048576 | f64 | first | 2.053913e-15 | 3.789233e-16 |
| 1048576 | f64 | second | 6.661338e-15 | 1.743677e-15 |
| 16 | f32 | first | 2.384186e-7 | 1.154474e-7 |
| 16 | f32 | second | 6.854534e-7 | 3.932876e-7 |
| 256 | f32 | first | 5.364418e-7 | 1.740660e-7 |
| 256 | f32 | second | 1.460314e-6 | 6.586235e-7 |
| 4096 | f32 | first | 1.162291e-6 | 3.549892e-7 |
| 4096 | f32 | second | 3.099442e-6 | 1.004846e-6 |
| 65536 | f32 | first | 1.102686e-6 | 2.373332e-7 |
| 65536 | f32 | second | 2.294779e-6 | 6.525593e-7 |
| 262144 | f32 | first | 1.341105e-6 | 2.584912e-7 |
| 262144 | f32 | second | 3.010035e-6 | 7.037913e-7 |
| 1048576 | f32 | first | 1.728535e-6 | 2.806761e-7 |
| 1048576 | f32 | second | 3.337860e-6 | 7.458232e-7 |
