# Fast Chebyshev transforms

The new Rust routines live in `ricemath_cheb::transform`. The four direct
routines keep their code, limit of 4097, and result bits. Each fast routine
adds `_fast` to the direct name. It accepts 1 to 2^24 finite entries.
The samples stay in rising point order. Coefficients use the full `c_0` convention.
Pass an output of the input length and caller scratch of
`fast_work_len::<T>(n)` entries. No routine allocates memory.

DCT-I uses an even extension of length `2(n-1)`. DCT-II and DCT-III use
length `2n` and a half-grid phase. The private FFT uses radix two at power
of two lengths and Bluestein convolution at all other lengths. The chirp
index is reduced as an integer before conversion. Twiddle recurrence
restarts after 32 steps. Angles use f64 libm; data arithmetic uses `T`.

Each direct and fast transform also has a `_u` form. Pass `input`, `std_dev`,
`out`, `uncertainty`, and `work`. A single deviation broadcasts to all inputs.
Otherwise there must be one deviation per input. Each deviation must be finite
and nonnegative. Errors name `std_dev`. Output uncertainty has the input units.
The errors of different inputs are independent. Correlated errors are not covered.

For a linear map `y = A x`, the variance is exactly
`sum_j (A_kj std_dev_j)^2`. The code uses
`cos(theta)^2 = (1 + cos(2 theta))/2` and one FFT to compute this sum.
It scales deviations before squaring. Roundoff can affect very small variances
when the two terms cancel; a negative rounded variance is clamped to zero.
Zero deviations give zero uncertainty. The value part calls the value routine
and has the same bits. There is no derivative approximation or Monte Carlo step.

The module `clenshaw` adds `eval_series_u` and `eval_series_on_u`.
These return `(value, standard_uncertainty)`. Coefficient errors are independent;
the coordinate and interval are exact. The variance is the sum of
`(T_k(x) std_dev_k)^2`. The direct evaluation limits still apply.

## Error checks

`tests/transform.rs` compares all four fast forms with direct forms at every
length from 1 to 200 and at 4097. The bound is
`256 eps sum(abs(input)) sqrt(n)`. Both precisions also replay all numeric
rows of the existing mpmath and numpy fixtures with their original bounds.
Uncertainty tests use independent direct sums of squared cosine kernels.
They check broadcast deviations, zeros, invalid inputs, and equal value bits.

Run `cargo test --offline --locked -j 2 --release --test transform fast_large_round_trip -- --nocapture`
to check random coefficients at lengths 2^10, 2^12, and 2^20 for both point
sets and both precisions. Debug tests cap this test at 2^12 to keep it short.
The maximum error bound is `512 eps log2(n)` for coefficients in [-0.5, 0.5].
The release test completed in 18.94 seconds in the measured run.

| Length | f64, second | f64, first | f32, second | f32, first |
|---|---:|---:|---:|---:|
| 2^10 | 2.23e-15 | 8.89e-16 | 3.28e-7 | 1.50e-7 |
| 2^12 | 2.11e-15 | 7.22e-16 | 3.28e-7 | 2.39e-7 |
| 2^20 | 7.00e-15 | 2.28e-15 | 5.97e-7 | 3.28e-7 |

These are measured upper bounds on maximum absolute coefficient error,
rounded up. They are not promises for every input scale or condition.

## Timing

Run `cargo run --offline --locked -j 2 --release --example fast_transform_timing`.
It measures ten calls per routine after allocating scratch. The sample lengths
are 16, 32, 64, 128, 256, 512, and 1024. The first sampled length where the
fast call won was 32 for second-kind forward, 16 for first-kind forward,
256 for second-kind inverse, and 32 for first-kind inverse. The second-kind
inverse times at 256 were close; 512 gives a clearer gain. These are measured
crossings on that sample grid. They depend on the platform and length factors.
There is no universal threshold or automatic dispatch.

| Routine, n = 1024 | Direct, microseconds | Fast, microseconds |
|---|---:|---:|
| Second-kind forward | 22912 | 727 |
| First-kind forward | 22532 | 91 |
| Second-kind inverse | 3471 | 713 |
| First-kind inverse | 3393 | 87 |
