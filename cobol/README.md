# ricemath-cheb for COBOL

**Languages:** [Rust](https://github.com/ricemath/ricemath-cheb/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-cheb/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-cheb/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-cheb/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-cheb/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-cheb/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-cheb/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-cheb/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-cheb/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-cheb/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-cheb/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-cheb/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-cheb/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-cheb/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-cheb/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-cheb/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-cheb/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-cheb/blob/main/vb/README.md)

The source folder is https://github.com/ricemath/ricemath-cheb/tree/main/cobol .

## What the library does

This library stores a smooth curve as a short list of numbers, called a Chebyshev series. From the list, you can read the curve at any point, find where it crosses zero, and find its slope and its area. Use it when you know a function at some points and want fast, accurate answers between those points.

In COBOL you call the C library of this project with `CALL`. The folder `cobol/copy` holds the copybooks. They name the structure of an error detail, the status codes and the limits.

## Install

You need GnuCOBOL 3 or later (`cobc`) and Rust to build the C library.

1. Get the source and build the C library:

```sh
git clone https://github.com/ricemath/ricemath-cheb
cd ricemath-cheb
cargo build --release -p ricemath-cheb-capi
```

2. Build your program with free format source. Name the copybook folder and the library folder. The option `-fstatic-call` makes each `CALL "name"` a direct call to the C library:

```sh
lib="$PWD/target/release"
cobc -x -free -fstatic-call -I cobol/copy -o example cobol/example/example.cob \
    -L "$lib" -Q "-Wl,-rpath,$lib" -lricemath_cheb_capi
./example
```

3. In your program, add `COPY "RMCHEB-STATUS.cpy".` and `COPY "RMCHEB-DETAIL.cpy".` to WORKING-STORAGE. Add `COPY "RMCHEB-TYPES.cpy".` when you pass an interval of type float.

## Example

This program reads the series 1 + 2 T1(x) + 3 T2(x) at x = 0.5. Then it calls the same function with an empty series, to show an error. The program is `cobol/example/example.cob`.

```cobol
*> SPDX-License-Identifier: MIT OR Apache-2.0
*> Example: evaluate the series 1 + 2 T1(x) + 3 T2(x) at x = 0.5, then show an error.
IDENTIFICATION DIVISION.
PROGRAM-ID. example.
DATA DIVISION.
WORKING-STORAGE SECTION.
COPY "RMCHEB-STATUS.cpy".
COPY "RMCHEB-DETAIL.cpy".
01 COEFFS-TABLE.
    05 COEFFS             USAGE COMP-2 OCCURS 3.
01 RESULT                 USAGE COMP-2.
01 X-VALUE                USAGE COMP-2 VALUE 0.5.
01 LEN                    USAGE BINARY-DOUBLE SIGNED VALUE 3.
01 LEN0                   USAGE BINARY-DOUBLE SIGNED VALUE 0.
01 PTR                    USAGE POINTER.
01 RC                     USAGE BINARY-LONG SIGNED.
01 KIND                   USAGE BINARY-LONG SIGNED.
01 ARG-NAME              PIC X(32).
01 SHOWN                  PIC -9.9(4).
PROCEDURE DIVISION.
MAIN.
    MOVE 1.0 TO COEFFS(1)
    MOVE 2.0 TO COEFFS(2)
    MOVE 3.0 TO COEFFS(3)
    SET PTR TO ADDRESS OF COEFFS(1)
    CALL "rm_cheb_eval_series" USING BY VALUE PTR BY VALUE LEN BY VALUE X-VALUE
        BY REFERENCE RESULT BY REFERENCE RM-CHEB-ERROR-DETAIL RETURNING RC
    IF RC = RM-CHEB-OK
        MOVE RESULT TO SHOWN
        DISPLAY "value at 0.5: " SHOWN
    END-IF
    CALL "rm_cheb_eval_series" USING BY VALUE PTR BY VALUE LEN0 BY VALUE X-VALUE
        BY REFERENCE RESULT BY REFERENCE RM-CHEB-ERROR-DETAIL RETURNING RC
    COMPUTE KIND = FUNCTION MOD(RC, 256)
    DISPLAY "status of an empty series: " KIND " (empty_slice)"
    MOVE RM-DETAIL-FIELD TO ARG-NAME
    INSPECT ARG-NAME REPLACING ALL LOW-VALUE BY SPACE
    DISPLAY "argument: " FUNCTION TRIM(ARG-NAME)
    STOP RUN.
END PROGRAM example.
```

Output:

<!-- expected output of cobol/example/example.cob -->
```text
value at 0.5:  0.5000
status of an empty series: +0000000005 (empty_slice)
argument: coeffs
```

## How to read an error

Each routine returns a number. It is 0 when the call worked. Then the result is valid.

When the number is not 0, it is `kind + 256 * (position + 1)`. Use `FUNCTION MOD(code, 256)` to get the kind. The position of the argument that the library rejects is `code / 256 - 1`, counted from 0, with the output arguments included. If the code is the kind alone, no argument is to blame.

| Kind | Name | Meaning |
|---|---|---|
| 1 | invalid_input | A value is not finite or is out of range. |
| 2 | too_large | A length is more than 4097 (more than 256 for a matrix order). |
| 3 | length_mismatch | Two lists must have the same length and do not. |
| 4 | slice_too_short | A list is shorter than the routine needs. |
| 5 | empty_slice | A list has no number in it. |
| 6 | no_convergence | The method did not finish. |
| 7 | null_pointer | An address is null where the length is more than 0. |
| 8 | panic | The library met an internal fault. The program goes on. |
| 9 | unknown_error | An error that has no name. |

For more, pass the structure `RM-CHEB-ERROR-DETAIL` (copybook `RMCHEB-DETAIL.cpy`) as the last argument. The library fills it. `RM-DETAIL-FIELD` holds the name of the argument. Unused bytes are NUL bytes: change them to spaces with `INSPECT ... REPLACING ALL LOW-VALUE BY SPACE`. Pass `BY VALUE` a null pointer to ask for no detail. A bad input never stops your program: you get the code.

`rm_cheb_error_kind`, `rm_cheb_error_kind_name`, `rm_cheb_status_name` and `rm_cheb_version` return a number or the address of a static NUL-ended text. Do not free the text.

## Common rules

- Pass a list (a slice) as two items, both `BY VALUE`: the address `SET ptr TO ADDRESS OF table(1)` then `BY VALUE ptr`, and the length as `USAGE BINARY-DOUBLE`.
- Pass a double as `USAGE COMP-2`. A range is two `COMP-2` items `BY VALUE`. For output, pass the item `BY REFERENCE`.
- Pass a float as `COMP-1` in a table. A float argument `BY VALUE` goes through `RM-F32-VALUE` and `RM-F32-PACKED`, and a float range through `RM-IV32-PACKED`. The copybook `RMCHEB-TYPES.cpy` explains why.
- Pass a count of type size_t as `USAGE BINARY-DOUBLE`. The result of each call is `RETURNING` a `USAGE BINARY-LONG` item.
- `hessenberg_eigenvalues` needs one extra `BY VALUE` item of `BINARY-DOUBLE` with value 0 before the `im` list. The reason is how a C call passes eight arguments. `cobol/test/replay.cob` shows the call.
- Numbers have no units of their own. Points are in the units of your range. Values are in the units of your function.
- You make each list before the call. The lengths are the sizes of your tables.
- The functions with a callback, `from_fn` and `from_fn_adaptive` (and their float forms), cannot be called from COBOL. A COBOL program that you name with `SET ... TO ENTRY` takes its arguments by address and returns an integer. The C library calls your function with a double or float in a register and reads a double or float back. The library takes no other route.

`eval_series_batch` and `eval_series_on_batch`: the other languages get the batch calls with a later task.

Not in this language: from_fn, from_fn_adaptive, `minimax`, `minimax_weighted`, `minimax_work_len`

The minimax functions take callbacks, so a COBOL program cannot call them. `minimax_work_len` gives the work size for `minimax` only.

## Functions

### chebyshev_points_first
C name: `rm_cheb_chebyshev_points_first` (float form: `rm_cheb_chebyshev_points_first_f32`).

**In plain words:** Gives you the places where you should read a function, when you want n points that stay inside the interval. Use it before you sample a function.

**Inputs:** `out`: a list to fill, length 1 to 4097. **Result:** the points from -1 to 1, without the ends.

### chebyshev_points_second
C name: `rm_cheb_chebyshev_points_second` (float form: `rm_cheb_chebyshev_points_second_f32`).

**In plain words:** Gives you the places where you should read a function, when you want n points that include both ends of the interval. Use it before you sample a function.

**Inputs:** `out`: a list to fill, length 1 to 4097. **Result:** the points from -1 to 1, with the ends.

### values_to_coeffs
C name: `rm_cheb_values_to_coeffs` (float form: `rm_cheb_values_to_coeffs_f32`).

**In plain words:** Turns n readings of a function into the n numbers of its series. Use it when you have samples and you want a series. The samples must come from the second-kind points.

**Inputs:** `values`: readings in rising order of the points, length 1 to 4097. `coeffs`: same length. **Result:** the series in `coeffs`.

### coeffs_to_values
C name: `rm_cheb_coeffs_to_values` (float form: `rm_cheb_coeffs_to_values_f32`).

**In plain words:** Turns the numbers of a series back into readings at the second-kind points. Use it when you have a series and you want samples.

**Inputs:** `coeffs`: length 1 to 4097. `values`: same length. **Result:** the values in `values`.

### values_first_to_coeffs
C name: `rm_cheb_values_first_to_coeffs` (float form: `rm_cheb_values_first_to_coeffs_f32`).

**In plain words:** Turns n readings of a function into the n numbers of its series. Use it when your samples come from the first-kind points.

**Inputs:** `values`: readings in rising order of the points, length 1 to 4097. `coeffs`: same length. **Result:** the series in `coeffs`.

### coeffs_to_values_first
C name: `rm_cheb_coeffs_to_values_first` (float form: `rm_cheb_coeffs_to_values_first_f32`).

**In plain words:** Turns the numbers of a series back into readings at the first-kind points. Use it when you want samples at those points.

**Inputs:** `coeffs`: length 1 to 4097. `values`: same length. **Result:** the values in `values`.

### eval_series
C name: `rm_cheb_eval_series` (float form: `rm_cheb_eval_series_f32`).

**In plain words:** Tells you the value of a series at one point, when the series lives on the range -1 to 1.

**Inputs:** `coeffs`: length 1 to 4097. `x`: the point, -1 to 1. **Result:** `y`, the value at `x`.

### eval_series_on
C name: `rm_cheb_eval_series_on` (float form: `rm_cheb_eval_series_on_f32`).

**In plain words:** Tells you the value of a series at one point of your own interval. Use it when your function does not live on -1 to 1.

**Inputs:** `interval`: the range. `coeffs`: length 1 to 4097. `t`: the point, in the units of the interval. **Result:** `y`, the value at `t`.

### barycentric_weights_second
C name: `rm_cheb_barycentric_weights_second` (float form: `rm_cheb_barycentric_weights_second_f32`).

**In plain words:** Gives you the fixed weights for n second-kind points. Use them to read a curve between its samples.

**Inputs:** `out`: a list to fill, length 1 to 4097. **Result:** one weight for each point, with no unit.

### barycentric_weights_first
C name: `rm_cheb_barycentric_weights_first` (float form: `rm_cheb_barycentric_weights_first_f32`).

**In plain words:** Gives you the fixed weights for n first-kind points. Use them to read a curve between its samples.

**Inputs:** `out`: a list to fill, length 1 to 4097. **Result:** one weight for each point, with no unit.

### barycentric_eval
C name: `rm_cheb_barycentric_eval` (float form: `rm_cheb_barycentric_eval_f32`).

**In plain words:** Tells you the value of a curve between its samples, with no series. Use it when you only have readings at the second-kind points.

**Inputs:** `values`: readings, length 1 to 4097. `x`: the point, -1 to 1. **Result:** `y`, the value at `x`.

### barycentric_eval_first
C name: `rm_cheb_barycentric_eval_first` (float form: `rm_cheb_barycentric_eval_first_f32`).

**In plain words:** Tells you the value of a curve between its samples, with no series. Use it when you only have readings at the first-kind points.

**Inputs:** `values`: readings, length 1 to 4097. `x`: the point, -1 to 1. **Result:** `y`, the value at `x`.

### derivative
C name: `rm_cheb_derivative` (float form: `rm_cheb_derivative_f32`).

**In plain words:** Gives you the series of the slope of a curve. Use it when you want to know how fast the curve changes.

**Inputs:** `interval`: the range. `coeffs`: length 1 to 4097. `out`: same length. **Result:** the slope series, in units of the curve per unit of the interval.

### integral
C name: `rm_cheb_integral` (float form: `rm_cheb_integral_f32`).

**In plain words:** Gives you the series of the area under a curve, counted from the left end. Use it when you want a running total.

**Inputs:** `interval`: the range. `coeffs`: length 1 to 4097. `out`: one longer than `coeffs`. **Result:** the area series, in units of the curve times units of the interval.

### definite_integral
C name: `rm_cheb_definite_integral` (float form: `rm_cheb_definite_integral_f32`).

**In plain words:** Tells you the total area under a curve from its left end to its right end. Use it when you want one number, not a series.

**Inputs:** `interval`: the range. `coeffs`: length 1 to 4097. **Result:** `area`, in units of the curve times units of the interval.

### series_add
C name: `rm_cheb_series_add` (float form: `rm_cheb_series_add_f32`).

**In plain words:** Adds two series. Use it when you add two curves that live on the same interval.

**Inputs:** `a`, `b`: series of length 1 to 4097. `out`: as long as the longer one. **Result:** the sum in `out`.

### series_multiply
C name: `rm_cheb_series_multiply` (float form: `rm_cheb_series_multiply_f32`).

**In plain words:** Multiplies two series. Use it when you multiply two curves that live on the same interval.

**Inputs:** `a`, `b`: series of length 1 to 4097. `out`: length 1 to 4097. **Result:** the product in `out`. Terms that do not fit are dropped.

### roots
C name: `rm_cheb_roots` (float form: `rm_cheb_roots_f32`).

**In plain words:** Finds the places where a curve equals zero. Use it when you ask where a value reaches a level. Subtract the level from the series first.

**Inputs:** `interval`: the range. `coeffs`: the series, degree d at most 256. `out`: at least d long. `work`: at least d*d + 2*d long. **Result:** `count` roots at the start of `out`, rising, in the units of the interval.

### hessenberg_eigenvalues
C name: `rm_cheb_hessenberg_eigenvalues` (float form: `rm_cheb_hessenberg_eigenvalues_f32`).

**In plain words:** Finds the eigenvalues of a square table of numbers that has zeros below its first lower diagonal. Use it when you already have such a table.

**Inputs:** `h`: n times n numbers, row by row. The call changes it. `n`: 1 to 256. `re`, `im`: length n. **Result:** the real and imaginary parts.

### Fast transforms and amplitude and phase
C names: `rm_cheb_values_to_coeffs_fast`, `rm_cheb_values_first_to_coeffs_fast`, `rm_cheb_coeffs_to_values_fast`, `rm_cheb_coeffs_to_values_first_fast` and `rm_cheb_fast_work_len` (each with a float form that ends in `_f32`), `rm_cheb_amplitude_phase` and `rm_cheb_amplitude_phase_f32`.

The four fast transforms do the same work as [values_to_coeffs](#values_to_coeffs), [values_first_to_coeffs](#values_first_to_coeffs), [coeffs_to_values](#coeffs_to_values) and [coeffs_to_values_first](#coeffs_to_values_first), with a fast cosine transform. Use them for long series. Call: input list (address, length), output list (address, length), `work` list (address, length), then the error detail. Input and output have the same length, 1 to 16777216. All inputs must be finite. The units are the same as in the plain forms. The result agrees with the plain form to a small multiple of rounding error, not bit for bit.

`CALL "rm_cheb_fast_work_len" USING BY VALUE n BY REFERENCE count BY REFERENCE RM-CHEB-ERROR-DETAIL RETURNING RC` gives in `count` (`USAGE BINARY-DOUBLE UNSIGNED`) the number of entries that `work` needs for `n` entries.

`CALL "rm_cheb_amplitude_phase" USING BY VALUE re BY VALUE re-std BY VALUE im BY VALUE im-std BY VALUE out-address BY VALUE 4 BY REFERENCE RM-CHEB-ERROR-DETAIL RETURNING RC` fills `out` (4 numbers): the amplitude, its standard deviation, the phase in radians, and its standard deviation. For the float form, each of the four floats needs its own packed item, as `RM-F32-PACKED` does (`cobol/test/replay.cob` shows it).

Errors: length mismatch for unequal lengths, slice too short for a short `work` (position 2), invalid input for NaN or infinity, a negative standard deviation, or an amplitude that is not larger than the noise.

Example. The program `cobol/test/replay.cob` calls these functions on the reference data, and `cobol/test/errors.cob` calls them with bad input. The same calls give this output (taken from the Fortran example of the same C library): for the values 1, 0, 1, `fast_work_len` gives 76 and the coefficients are 0.5, 0 (to rounding) and 0.5. For re 3, im 4 and no noise, `amplitude_phase` gives the amplitude 5, the phase 0.927295 and standard deviations 0.

`from_fn_adaptive` is not in this language, for the reason in the common rules: a callback cannot be a COBOL program.

## More functions

### Readings with a standard deviation
C names: `rm_cheb_values_to_coeffs_u`, `rm_cheb_coeffs_to_values_u` and `rm_cheb_eval_series_u` (each with a float form that ends in `_f32`).

`rm_cheb_values_to_coeffs_u` (values, std_dev, coeffs, coeffs_std) does the work of [values_to_coeffs](#values_to_coeffs) and gives a standard deviation for each number. `rm_cheb_coeffs_to_values_u` (coeffs, std_dev, values, values_std) does the work of [coeffs_to_values](#coeffs_to_values). `rm_cheb_eval_series_u` (coeffs, std_dev, x, y, y_std) does the work of [eval_series](#eval_series) and gives the value and its standard deviation. Each standard deviation must be finite and not negative. Errors: invalid input for NaN, infinity or a negative standard deviation, length mismatch for unequal lengths. `cobol/test/replay.cob` and `cobol/test/errors.cob` call all three.

### Slopes between samples
`rm_cheb_barycentric_derivative` (values, x, y) and `rm_cheb_barycentric_derivative_first` (values, x, y) give the slope at `x` (-1 to 1) from readings at the second-kind or first-kind points. The slope is per unit of the range -1 to 1.

### Lowest and highest points
`rm_cheb_series_extrema` (interval, coeffs, out, work) fills `out` (length 4) with the place of the lowest value, the lowest value, the place of the highest value and the highest value. For degree d, `work` is at least `the length of `coeffs` + d*d + 2*d` long.

### Divide and compose series
`rm_cheb_series_quotient` (a, b, coeffs, work) gives the series of `a` divided by `b`. `b` must not be zero at a sample. `rm_cheb_series_compose` (f, g, coeffs, work) gives the series of `f` of `g`. The values of `g` must stay from -1 to 1. In both, `work` is twice as long as `coeffs`.

### Change of form
`rm_cheb_series_multiply_x` (coeffs, out) gives x times the series; `out` is one longer. `rm_cheb_series_from_monomial` (a, out) turns the numbers of 1, x, x*x and so on into a series. `rm_cheb_series_to_monomial` (coeffs, out, work) does the reverse; `work` is twice as long as `coeffs`.

### More slopes and areas
`rm_cheb_derivative_at` (interval, coeffs, t, y) gives the slope at `t`. `rm_cheb_derivative_n` (interval, coeffs, m, out) gives the series of the m-th slope; `out` is as long as `coeffs`. `rm_cheb_integral_between` (interval, coeffs, u, v, area) gives the area from `u` to `v`. `t`, `u` and `v` are in the units of the interval.

### Area weights
`rm_cheb_clenshaw_curtis_weights` (out) and `rm_cheb_fejer_weights` (out) fill `out` (length 1 to 4097) with weights. The sum of weights times readings is the area from -1 to 1. Use readings at the second-kind points for the first and at the first-kind points for the second.

## Release notes

### 0.1.1 (2026-12-17)

First COBOL binding. It has copybooks, an example and a test that calls every routine except the two with a callback.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-cheb/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-cheb/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
