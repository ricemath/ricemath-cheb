# Numbers with an uncertainty

A reading from an instrument is not exact. This page shows how to give each reading a standard
deviation and get a standard deviation for each result. `ricemath-cheb` has this form for the
second-kind transforms, for series evaluation and for amplitude and phase.

## A plain call

A plain call takes the readings and gives the series numbers. It has no uncertainty.

```rust
use ricemath_cheb::values_to_coeffs;
let values = [1.0_f64, 2.0, 4.0];
let mut coeffs = [0.0; 3];
values_to_coeffs(&values, &mut coeffs)?;
println!("coeffs {:.4} {:.4} {:.4}", coeffs[0], coeffs[1], coeffs[2]);
# Ok::<(), ricemath_cheb::Error>(())
```

```text
coeffs 2.2500 1.5000 0.2500
```

## Without uncertainty nothing changes

A call with the suffix `_u` gives the same numbers, with the same bits, as the plain call. It only
adds a second output with the standard deviation of each number. When every `std_dev` is 0, that
second output is 0 and the first output is still the plain result.

## Which form this library has

Each `_u` function takes `std_dev`: an array beside the data, with one entry for each input, or one
entry that holds for all inputs. There is no call with one standard deviation for a whole record
other than that one-entry form. The functions are `values_to_coeffs_u`, `coeffs_to_values_u`,
`eval_series_u` and `amplitude_phase`.

`amplitude_phase` already takes a standard deviation for each component. It returns the
amplitude, its standard deviation, the phase and its standard deviation. It needs no separate
`amplitude_phase_u` form.

The four barycentric calls (`barycentric_eval`, `barycentric_eval_first`,
`barycentric_derivative` and `barycentric_derivative_first`) take a list of samples.
`derivative_at` and `integral_between` take a list of coefficients. These calls evaluate an
interpolant, a derivative or an integral, rather than a sum or a mean of the readings. They have
no uncertainty form. Use Monte Carlo in the caller: draw input lists from the measurement
model, call the plain function for each list, and estimate the result's standard deviation.
Include uncertain evaluation points or interval endpoints in the draws when needed. The
reasons are in `docs/number-forms/barycentric.tsv` and `docs/number-forms/calculus.tsv`.

## When to use it

Use it when each reading has its own known error, for example the noise of a sensor, and you want
the error of the series numbers. Each error is independent of the others: no covariance is used.

## What std_dev means

`std_dev` is one standard deviation of a reading, in the unit of that reading. It is finite and not
negative. A `std_dev` of 0 is an exact number. A negative, NaN or infinite entry is an error. A
length that is not 1 and not the length of the data is an error.

## An example from daily work

Three readings of a sensor are 1, 2 and 4. Each has a standard deviation of 0.1. Put the plain call
and the `_u` call side by side.

```rust
use ricemath_cheb::values_to_coeffs;
use ricemath_cheb::uncertainty::values_to_coeffs_u;
let values = [1.0_f64, 2.0, 4.0];
let mut coeffs = [0.0; 3];
let mut std = [0.0; 3];
values_to_coeffs(&values, &mut coeffs)?;
println!("plain {:.4} {:.4} {:.4}", coeffs[0], coeffs[1], coeffs[2]);
values_to_coeffs_u(&values, &[0.1], &mut coeffs, &mut std)?;
println!("value {:.4} {:.4} {:.4}", coeffs[0], coeffs[1], coeffs[2]);
println!("std   {:.4} {:.4} {:.4}", std[0], std[1], std[2]);
values_to_coeffs_u(&values, &[0.0], &mut coeffs, &mut std)?;
println!("exact {:.4} {:.4} {:.4}", std[0], std[1], std[2]);
# Ok::<(), ricemath_cheb::Error>(())
```

```text
plain 2.2500 1.5000 0.2500
value 2.2500 1.5000 0.2500
std   0.0612 0.0707 0.0612
exact 0.0000 0.0000 0.0000
```

The same call in other languages that have it now (see each page for the full text):

- C: `rm_cheb_values_to_coeffs_u(values, std_dev, coeffs, coeffs_std, &detail)`, see [the C library](../c-api.md).
- Perl: `values_to_coeffs_u(\@values, \@std_dev, \@c, \@s);`, see [the Perl page](../perl.md).
- MATLAB: `out = ricemath.cheb.values_to_coeffs_u([1 0 1], 0.1);`, see [the MATLAB page](../matlab.md).
- Python: `values_to_coeffs_u(values, std_dev, coeffs, coeffs_std)`, see [the Python page](../python.md).
- Go: `ValuesToCoeffsU(values, stdDev, coeffs, coeffsStd)`.
- Excel: the optional `std_dev` argument of `VALUES_TO_COEFFS`, see [the Excel add-in page](../excel-xll.md).

## A warning and an unavailable result

This library gives no warning value. A result is a number with its standard deviation, or an error.
`amplitude_phase` gives the error `InvalidInput` (name `amplitude`) when the amplitude is not larger
than the combined noise of `re` and `im`: the phase has no meaning there.

```rust
use ricemath_cheb::uncertainty::amplitude_phase;
let result = amplitude_phase(0.1_f64, 1.0, 0.1, 1.0);
println!("{}", result.is_err());
```

```text
true
```

## Inputs that depend on each other

The method takes the errors of two inputs as independent. It does not use or return a covariance.
When your readings share an error, for example one drift, the standard deviations here are too
small or too large. Handle that error outside this library.

## First order

`values_to_coeffs_u`, `coeffs_to_values_u` and `eval_series_u` are linear maps, so their variances
are exact: `var(y_k) = sum_j (A_kj std_j)^2`. `amplitude_phase` is not linear. It uses the first
order step with the slopes of the amplitude and the phase. It is good when the standard deviations
are small against the amplitude.

## Exact and measured settings

Exact: the point positions, the interval and the kernel of each transform. Measured: the data and
its `std_dev`. Only the measured values carry an uncertainty.

See also: [Chebyshev coefficients from function values](chebyshev-coefficients-from-values.md).
