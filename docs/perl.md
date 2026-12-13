# Math::RiceMath::Cheb, for Perl

**Languages:** [Rust](https://github.com/ricemath/ricemath-cheb/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-cheb/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-cheb/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-cheb/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-cheb/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-cheb/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-cheb/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-cheb/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-cheb/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-cheb/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-cheb/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-cheb/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-cheb/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-cheb/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-cheb/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-cheb/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-cheb/blob/main/docs/pages/under-construction.md#vb)

The module `Math::RiceMath::Cheb` is the Perl form of the library `ricemath-cheb`. Many real problems need a smooth curve, for example the path of a heated metal bar or the load on a beam. A computer cannot store a whole curve. This library stores a curve as a short list of numbers. We call that list a Chebyshev series. From the list, you can read the curve at any point, find where it crosses zero, and find its slope and its area. Engineers and scientists use it when they know a function at some points and want fast, accurate answers between those points. Example: you measure the temperature of a bar at 9 places. The library turns the 9 readings into a series. Then it tells you the temperature at any place on the bar, and the place where it reaches 50 degrees.

It calls the Rust library through its C interface with `FFI::Platypus`. For equal input bits, the results have the bits of the Rust core.

## Install

The module is not on CPAN. Build it from a checkout of the repository. You need a Rust toolchain, Perl 5.20 or newer and `FFI::Platypus` 2.00 or newer.

```sh
git clone https://github.com/ricemath/ricemath-cheb
cd ricemath-cheb
cargo build --release -p ricemath-cheb-capi
perl -Iperl/lib perl/examples/example.pl
```

- Platforms: Linux and macOS. The loader uses `target/release/libricemath_cheb_capi.so` on Linux and `target/release/libricemath_cheb_capi.dylib` on macOS.
- To use another shared library, set `RICEMATH_CHEB_LIB` to its full path. Use this after you install the Perl files outside the checkout.
- Use `-Iperl/lib` for commands in the checkout, or add `perl/lib` to `PERL5LIB`.
- If the library is missing, the first numeric call throws `Math::RiceMath::Cheb::Error::LibraryNotFound`. The `use` line alone does not load the library.

Import line. No name is exported by default:

```perl
use Math::RiceMath::Cheb qw(eval_series);
```

## Quick start

One program that gets results and one error. It makes points, builds the series of t squared on [0, 2], reads it, integrates it, finds a root of a line, and catches an empty-array error. The output uses a fixed number of decimal places.

```perl
package main;
use strict;
use warnings;
use Carp                 qw(croak);
use Math::RiceMath::Cheb qw(chebyshev_points_second_f32 from_fn eval_series_on
    definite_integral roots eval_series);

my @points = (0) x 3;
chebyshev_points_second_f32( \@points );
printf "points: %.0f %.0f %.0f\n", @points;

my $interval = [ 0, 2 ];
my @coeffs   = (0) x 5;
my @work     = (0) x 5;
from_fn( sub { return $_[0] * $_[0] }, $interval, \@coeffs, \@work );
printf "value: %.6f\n",    eval_series_on( $interval, \@coeffs, 1.5 );
printf "integral: %.6f\n", definite_integral( $interval, \@coeffs );

my @roots   = (0);
my @scratch = (0) x 3;
my $count   = roots( [ -1, 1 ], [ 0.25, 1 ], \@roots, \@scratch );
printf "roots: %d %.6f\n", $count, $roots[0];

my $ok    = eval { eval_series( [], 0 ); 1 };
my $error = $@;
croak 'Expected EmptySlice'
    if $ok
    || !ref $error
    || !$error->isa('Math::RiceMath::Cheb::Error::EmptySlice');
printf "error: %s at %s (status %d)\n", $error->kind_name, $error->field, $error->status;

1;
```

<!-- expected output of perl/examples/example.pl -->
```text
points: -1 0 1
value: 2.250000
integral: 2.666667
roots: 1 -0.250000
error: empty_slice at coeffs (status 261)
```

## Functions

Each function has a form for double precision and a form with the suffix `_f32` for single precision. The arguments and the result type are the same in both. The `_f32` form rounds the inputs and the results of your callbacks to a C `float`.

- An array argument is an array reference, such as `\@coeffs` or `[1, 2]`.
- An interval is `[a, b]`, with finite ends and `a` below `b`.
- Make the output and work arrays with their length before the call. The module does not size them. Perl does not resize them.
- A function that has no result returns `undef` and fills the arrays that you gave.
- A callback `f` is a code reference. It takes one number and returns a number.
- Do not share one writable array between two calls in progress.
- Each example below is the body of a script. The test of this page adds `use strict`, `use warnings` and the import of every name, runs the body, and compares the printed text with the block after it.

| Functions | Meaning |
|---|---|
| [`chebyshev_points_first`](#chebyshev_points_first), `chebyshev_points_first_f32` | Gives you the places where you should read a function, when you want n points that stay inside the interval. |
| [`chebyshev_points_second`](#chebyshev_points_second), `chebyshev_points_second_f32` | Gives you the places where you should read a function, when you want n points that include both ends of the interval. |
| [`values_to_coeffs`](#values_to_coeffs), `values_to_coeffs_f32` | Turns n readings of a function into the n numbers of its series. |
| [`coeffs_to_values`](#coeffs_to_values), `coeffs_to_values_f32` | Turns the numbers of a series back into readings at the second-kind points. |
| [`values_first_to_coeffs`](#values_first_to_coeffs), `values_first_to_coeffs_f32` | Turns n readings of a function into the n numbers of its series. |
| [`coeffs_to_values_first`](#coeffs_to_values_first), `coeffs_to_values_first_f32` | Turns the numbers of a series back into readings at the first-kind points. |
| [`eval_series`](#eval_series), `eval_series_f32` | Tells you the value of a series at one point, when the series lives on the range -1 to 1. |
| [`eval_series_on`](#eval_series_on), `eval_series_on_f32` | Tells you the value of a series at one point of your own interval. |
| [`barycentric_weights_second`](#barycentric_weights_second), `barycentric_weights_second_f32` | Gives you the fixed weights for n second-kind points. |
| [`barycentric_weights_first`](#barycentric_weights_first), `barycentric_weights_first_f32` | Gives you the fixed weights for n first-kind points. |
| [`barycentric_eval`](#barycentric_eval), `barycentric_eval_f32` | Tells you the value of a curve between its samples, with no series. |
| [`barycentric_eval_first`](#barycentric_eval_first), `barycentric_eval_first_f32` | Tells you the value of a curve between its samples, with no series. |
| [`barycentric_derivative`](#barycentric_derivative), `barycentric_derivative_f32` | Tells you the slope of a curve between its samples, with no series. |
| [`barycentric_derivative_first`](#barycentric_derivative_first), `barycentric_derivative_first_f32` | Tells you the slope of a curve between its samples, with no series. |
| [`from_fn`](#from_fn), `from_fn_f32` | Builds a series from a function that you can call. |
| [`from_fn_adaptive`](#from_fn_adaptive), `from_fn_adaptive_f32` | Builds a series from a function, and picks the number of terms for you. |
| [`derivative`](#derivative), `derivative_f32` | Gives you the series of the slope of a curve. |
| [`integral`](#integral), `integral_f32` | Gives you the series of the area under a curve, counted from the left end. |
| [`definite_integral`](#definite_integral), `definite_integral_f32` | Tells you the total area under a curve from its left end to its right end. |
| [`derivative_at`](#derivative_at), `derivative_at_f32` | Tells you the slope of a curve at one point, with no need to build the slope series first. |
| [`derivative_n`](#derivative_n), `derivative_n_f32` | Gives you the series of the m-th slope of a curve. |
| [`integral_between`](#integral_between), `integral_between_f32` | Tells you the area under a curve between two points that you choose. |
| [`clenshaw_curtis_weights`](#clenshaw_curtis_weights), `clenshaw_curtis_weights_f32` | Gives you the fixed numbers for an area rule on n second-kind points. |
| [`fejer_weights`](#fejer_weights), `fejer_weights_f32` | Gives you the fixed numbers for an area rule on n first-kind points. |
| [`series_add`](#series_add), `series_add_f32` | Adds two series. |
| [`series_multiply`](#series_multiply), `series_multiply_f32` | Multiplies two series. |
| [`series_multiply_x`](#series_multiply_x), `series_multiply_x_f32` | Multiplies a series by the plain variable x. |
| [`series_from_monomial`](#series_from_monomial), `series_from_monomial_f32` | Turns a list of plain powers of x (a + b x + c x squared and so on) into a Chebyshev series. |
| [`series_to_monomial`](#series_to_monomial), `series_to_monomial_f32` | Turns a Chebyshev series into a list of plain powers of x (a + b x + c x squared and so on). |
| [`series_quotient`](#series_quotient), `series_quotient_f32` | Divides one series by another. |
| [`series_compose`](#series_compose), `series_compose_f32` | Puts one series inside another, to give f of g of x. |
| [`hessenberg_eigenvalues`](#hessenberg_eigenvalues), `hessenberg_eigenvalues_f32` | Finds the eigenvalues of a square table of numbers that has zeros below its first lower diagonal. |
| [`roots`](#roots), `roots_f32` | Finds the places where a curve equals zero. |
| [`series_extrema`](#series_extrema), `series_extrema_f32` | Finds the lowest and the highest value of a curve on its interval, and the places where they happen. |

### `chebyshev_points_first`

- **In plain words:** Gives you the places where you should read a function, when you want n points that stay inside the interval. Use it before you sample a function.
- **Call:** `use Math::RiceMath::Cheb qw(chebyshev_points_first);` then `chebyshev_points_first(\@out);` For single precision, call `chebyshev_points_first_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `out` | array reference of numbers | none | list to fill. Its length n is the number of points. | 1 to 4097 entries |

- **Result:** Nothing (`undef`). The points fill `out`, from -1 up to 1, without the ends. They are unit-interval coordinates (no unit).
- **Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `Math::RiceMath::Cheb::Error::EmptySlice` | `out` has no entry | Give at least one entry. |
| `Math::RiceMath::Cheb::Error::TooLarge` | `out` is longer than 4097 entries | Use 4097 entries or fewer. |

- **Example:**

```perl
my @out = (0) x 4;
chebyshev_points_first(\@out);
printf "[%s]\n", join ' ', map { sprintf '%.4f', $_ } @out;
```

```text
[-0.9239 -0.3827 0.3827 0.9239]
```

- **Method:** It uses the cosine formula for the first-kind points.

### `chebyshev_points_second`

- **In plain words:** Gives you the places where you should read a function, when you want n points that include both ends of the interval. Use it before you sample a function.
- **Call:** `use Math::RiceMath::Cheb qw(chebyshev_points_second);` then `chebyshev_points_second(\@out);` For single precision, call `chebyshev_points_second_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `out` | array reference of numbers | none | list to fill. Its length n is the number of points. | 1 to 4097 entries |

- **Result:** Nothing (`undef`). The points fill `out`, from -1 up to 1, with both ends. They are unit-interval coordinates (no unit).
- **Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `Math::RiceMath::Cheb::Error::EmptySlice` | `out` has no entry | Give at least one entry. |
| `Math::RiceMath::Cheb::Error::TooLarge` | `out` is longer than 4097 entries | Use 4097 entries or fewer. |

- **Example:**

```perl
my @out = (0) x 5;
chebyshev_points_second(\@out);
printf "[%s]\n", join ' ', map { sprintf '%.4f', $_ } @out;
```

```text
[-1.0000 -0.7071 0.0000 0.7071 1.0000]
```

- **Method:** It uses the cosine formula for the second-kind points.

### `values_to_coeffs`

- **In plain words:** Turns n readings of a function into the n numbers of its series. Use it when you have samples and you want a series. The samples must come from the second-kind points.
- **Call:** `use Math::RiceMath::Cheb qw(values_to_coeffs);` then `values_to_coeffs(\@values, \@coeffs);` For single precision, call `values_to_coeffs_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | array reference of numbers | units of the curve | readings at the second-kind points, rising order | 1 to 4097 entries, each finite |
| `coeffs` | array reference of numbers | units of the curve | list to fill | same length as `values` |

- **Result:** Nothing (`undef`). The answer fills `coeffs`.
- **Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `Math::RiceMath::Cheb::Error::EmptySlice` | `values` has no entry | Give at least one entry. |
| `Math::RiceMath::Cheb::Error::TooLarge` | `values` is longer than 4097 entries | Use 4097 entries or fewer. |
| `Math::RiceMath::Cheb::Error::InvalidInput` | A number in `values` is not finite | Give finite numbers. |
| `Math::RiceMath::Cheb::Error::LengthMismatch` | `coeffs` has the wrong length | Make it the length that Inputs gives. |

- **Example:**

```perl
my @values = (1, 0, 1);
my @coeffs = (0) x 3;
values_to_coeffs(\@values, \@coeffs);
printf "[%s]\n", join ' ', map { sprintf '%.4f', $_ } @coeffs;
```

```text
[0.5000 -0.0000 0.5000]
```

- **Method:** It applies a cosine transform to the values.

### `coeffs_to_values`

- **In plain words:** Turns the numbers of a series back into readings at the second-kind points. Use it when you have a series and you want samples.
- **Call:** `use Math::RiceMath::Cheb qw(coeffs_to_values);` then `coeffs_to_values(\@coeffs, \@values);` For single precision, call `coeffs_to_values_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `coeffs` | array reference of numbers | units of the curve | the series | 1 to 4097 entries, each finite |
| `values` | array reference of numbers | units of the curve | list to fill | same length as `coeffs` |

- **Result:** Nothing (`undef`). The answer fills `values`.
- **Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `Math::RiceMath::Cheb::Error::EmptySlice` | `coeffs` has no entry | Give at least one entry. |
| `Math::RiceMath::Cheb::Error::TooLarge` | `coeffs` is longer than 4097 entries | Use 4097 entries or fewer. |
| `Math::RiceMath::Cheb::Error::InvalidInput` | A number in `coeffs` is not finite | Give finite numbers. |
| `Math::RiceMath::Cheb::Error::LengthMismatch` | `values` has the wrong length | Make it the length that Inputs gives. |

- **Example:**

```perl
my @coeffs = (0.5, 0, 0.5);
my @values = (0) x 3;
coeffs_to_values(\@coeffs, \@values);
printf "[%s]\n", join ' ', map { sprintf '%.4f', $_ } @values;
```

```text
[1.0000 0.0000 1.0000]
```

- **Method:** It reads the series at each point with the Clenshaw method.

### `values_first_to_coeffs`

- **In plain words:** Turns n readings of a function into the n numbers of its series. Use it when your samples come from the first-kind points.
- **Call:** `use Math::RiceMath::Cheb qw(values_first_to_coeffs);` then `values_first_to_coeffs(\@values, \@coeffs);` For single precision, call `values_first_to_coeffs_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | array reference of numbers | units of the curve | readings at the first-kind points, rising order | 1 to 4097 entries, each finite |
| `coeffs` | array reference of numbers | units of the curve | list to fill | same length as `values` |

- **Result:** Nothing (`undef`). The answer fills `coeffs`.
- **Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `Math::RiceMath::Cheb::Error::EmptySlice` | `values` has no entry | Give at least one entry. |
| `Math::RiceMath::Cheb::Error::TooLarge` | `values` is longer than 4097 entries | Use 4097 entries or fewer. |
| `Math::RiceMath::Cheb::Error::InvalidInput` | A number in `values` is not finite | Give finite numbers. |
| `Math::RiceMath::Cheb::Error::LengthMismatch` | `coeffs` has the wrong length | Make it the length that Inputs gives. |

- **Example:**

```perl
my @values = (0.75, 0, 0.75);
my @coeffs = (0) x 3;
values_first_to_coeffs(\@values, \@coeffs);
printf "[%s]\n", join ' ', map { sprintf '%.4f', $_ } @coeffs;
```

```text
[0.5000 -0.0000 0.5000]
```

- **Method:** It applies a cosine transform for the first-kind points.

### `coeffs_to_values_first`

- **In plain words:** Turns the numbers of a series back into readings at the first-kind points. Use it when you want samples at those points.
- **Call:** `use Math::RiceMath::Cheb qw(coeffs_to_values_first);` then `coeffs_to_values_first(\@coeffs, \@values);` For single precision, call `coeffs_to_values_first_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `coeffs` | array reference of numbers | units of the curve | the series | 1 to 4097 entries, each finite |
| `values` | array reference of numbers | units of the curve | list to fill | same length as `coeffs` |

- **Result:** Nothing (`undef`). The answer fills `values`.
- **Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `Math::RiceMath::Cheb::Error::EmptySlice` | `coeffs` has no entry | Give at least one entry. |
| `Math::RiceMath::Cheb::Error::TooLarge` | `coeffs` is longer than 4097 entries | Use 4097 entries or fewer. |
| `Math::RiceMath::Cheb::Error::InvalidInput` | A number in `coeffs` is not finite | Give finite numbers. |
| `Math::RiceMath::Cheb::Error::LengthMismatch` | `values` has the wrong length | Make it the length that Inputs gives. |

- **Example:**

```perl
my @coeffs = (0.5, 0, 0.5);
my @values = (0) x 3;
coeffs_to_values_first(\@coeffs, \@values);
printf "[%s]\n", join ' ', map { sprintf '%.4f', $_ } @values;
```

```text
[0.7500 0.0000 0.7500]
```

- **Method:** It reads the series at each point with the Clenshaw method.

### `eval_series`

- **In plain words:** Tells you the value of a series at one point, when the series lives on the range -1 to 1.
- **Call:** `use Math::RiceMath::Cheb qw(eval_series);` then `my $v = eval_series(\@coeffs, $x);` For single precision, call `eval_series_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `coeffs` | array reference of numbers | units of the curve | the series, one number for each term | 1 to 4097 entries, each finite |
| `x` | number | none | the point to read | finite. Best for -1 to 1 |

- **Result:** The value of the series at `x`, in the units of the curve.
- **Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `Math::RiceMath::Cheb::Error::EmptySlice` | `coeffs` has no entry | Give at least one entry. |
| `Math::RiceMath::Cheb::Error::TooLarge` | `coeffs` is longer than 4097 entries | Use 4097 entries or fewer. |
| `Math::RiceMath::Cheb::Error::InvalidInput` | A number in `coeffs` is not finite | Give finite numbers. |
| `Math::RiceMath::Cheb::Error::InvalidInput` | `x` is not finite | Give a finite `x`. |

- **Example:**

```perl
my @coeffs = (0.5, 0, 0.5);
my $v = eval_series(\@coeffs, 0.5);
printf "%.6f\n", $v;
```

```text
0.250000
```

- **Method:** It uses the Clenshaw method.

### `eval_series_on`

- **In plain words:** Tells you the value of a series at one point of your own interval. Use it when your function does not live on -1 to 1.
- **Call:** `use Math::RiceMath::Cheb qw(eval_series_on);` then `my $v = eval_series_on($interval, \@coeffs, $t);` For single precision, call `eval_series_on_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `interval` | array reference `[a, b]` | units of t | the range of the series, as `[a, b]` | finite ends, `a` below `b` |
| `coeffs` | array reference of numbers | units of the curve | the series, one number for each term | 1 to 4097 entries, each finite |
| `t` | number | units of the interval | the point to read | finite. Best from `a` to `b` |

- **Result:** The value of the series at `t`, in the units of the curve.
- **Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `Math::RiceMath::Cheb::Error::EmptySlice` | `coeffs` has no entry | Give at least one entry. |
| `Math::RiceMath::Cheb::Error::TooLarge` | `coeffs` is longer than 4097 entries | Use 4097 entries or fewer. |
| `Math::RiceMath::Cheb::Error::InvalidInput` | A number in `coeffs` is not finite | Give finite numbers. |
| `Math::RiceMath::Cheb::Error::InvalidInput` | `t` is not finite | Give a finite `t`. |

- **Example:**

```perl
my @coeffs = (1.5, 2, 0.5);
my $v = eval_series_on([0, 2], \@coeffs, 1.5);
printf "%.6f\n", $v;
```

```text
2.250000
```

- **Method:** It moves `t` to the unit interval, then uses the Clenshaw method.

### `barycentric_weights_second`

- **In plain words:** Gives you the fixed weights for n second-kind points. Use them to read a curve between its samples.
- **Call:** `use Math::RiceMath::Cheb qw(barycentric_weights_second);` then `barycentric_weights_second(\@out);` For single precision, call `barycentric_weights_second_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `out` | array reference of numbers | none | list to fill. Its length n is the number of points. | 1 to 4097 entries |

- **Result:** Nothing (`undef`). The n weights for the second-kind points fill `out`.
- **Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `Math::RiceMath::Cheb::Error::EmptySlice` | `out` has no entry | Give at least one entry. |
| `Math::RiceMath::Cheb::Error::TooLarge` | `out` is longer than 4097 entries | Use 4097 entries or fewer. |

- **Example:**

```perl
my @out = (0) x 4;
barycentric_weights_second(\@out);
printf "[%s]\n", join ' ', map { sprintf '%.4f', $_ } @out;
```

```text
[0.5000 -1.0000 1.0000 -0.5000]
```

- **Method:** It uses the closed formula for the weights, which alternate in sign.

### `barycentric_weights_first`

- **In plain words:** Gives you the fixed weights for n first-kind points. Use them to read a curve between its samples.
- **Call:** `use Math::RiceMath::Cheb qw(barycentric_weights_first);` then `barycentric_weights_first(\@out);` For single precision, call `barycentric_weights_first_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `out` | array reference of numbers | none | list to fill. Its length n is the number of points. | 1 to 4097 entries |

- **Result:** Nothing (`undef`). The n weights for the first-kind points fill `out`.
- **Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `Math::RiceMath::Cheb::Error::EmptySlice` | `out` has no entry | Give at least one entry. |
| `Math::RiceMath::Cheb::Error::TooLarge` | `out` is longer than 4097 entries | Use 4097 entries or fewer. |

- **Example:**

```perl
my @out = (0) x 4;
barycentric_weights_first(\@out);
printf "[%s]\n", join ' ', map { sprintf '%.4f', $_ } @out;
```

```text
[0.3827 -0.9239 0.9239 -0.3827]
```

- **Method:** It uses the closed formula for the first-kind weights.

### `barycentric_eval`

- **In plain words:** Tells you the value of a curve between its samples, with no series. Use it when you only have readings at the second-kind points.
- **Call:** `use Math::RiceMath::Cheb qw(barycentric_eval);` then `my $v = barycentric_eval(\@values, $x);` For single precision, call `barycentric_eval_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | array reference of numbers | units of the curve | readings at the second-kind points, rising order | 1 to 4097 entries, each finite |
| `x` | number | none | the point to read | finite. Best for -1 to 1 |

- **Result:** The value at `x`, in the units of the curve.
- **Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `Math::RiceMath::Cheb::Error::EmptySlice` | `values` has no entry | Give at least one entry. |
| `Math::RiceMath::Cheb::Error::TooLarge` | `values` is longer than 4097 entries | Use 4097 entries or fewer. |
| `Math::RiceMath::Cheb::Error::InvalidInput` | A reading is not finite | Give finite numbers. |
| `Math::RiceMath::Cheb::Error::InvalidInput` | `x` is not finite | Give a finite `x`. |

- **Example:**

```perl
my @values = (1, 0, 1);
my $v = barycentric_eval(\@values, 0.5);
printf "%.6f\n", $v;
```

```text
0.250000
```

- **Method:** It uses the barycentric formula with the second-kind weights.

### `barycentric_eval_first`

- **In plain words:** Tells you the value of a curve between its samples, with no series. Use it when you only have readings at the first-kind points.
- **Call:** `use Math::RiceMath::Cheb qw(barycentric_eval_first);` then `my $v = barycentric_eval_first(\@values, $x);` For single precision, call `barycentric_eval_first_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | array reference of numbers | units of the curve | readings at the first-kind points, rising order | 1 to 4097 entries, each finite |
| `x` | number | none | the point to read | finite. Best for -1 to 1 |

- **Result:** The value at `x`, in the units of the curve.
- **Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `Math::RiceMath::Cheb::Error::EmptySlice` | `values` has no entry | Give at least one entry. |
| `Math::RiceMath::Cheb::Error::TooLarge` | `values` is longer than 4097 entries | Use 4097 entries or fewer. |
| `Math::RiceMath::Cheb::Error::InvalidInput` | A reading is not finite | Give finite numbers. |
| `Math::RiceMath::Cheb::Error::InvalidInput` | `x` is not finite | Give a finite `x`. |

- **Example:**

```perl
my @values = (0.75, 0, 0.75);
my $v = barycentric_eval_first(\@values, 0.5);
printf "%.6f\n", $v;
```

```text
0.250000
```

- **Method:** It uses the barycentric formula with the first-kind weights.

### `barycentric_derivative`

- **In plain words:** Tells you the slope of a curve between its samples, with no series. Use it when you only have readings at the second-kind points.
- **Call:** `use Math::RiceMath::Cheb qw(barycentric_derivative);` then `my $v = barycentric_derivative(\@values, $x);` For single precision, call `barycentric_derivative_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | array reference of numbers | units of the curve | readings at the second-kind points, rising order | 1 to 4097 entries, each finite |
| `x` | number | none | the point to read | finite. Best for -1 to 1 |

- **Result:** The slope of the curve at `x`, in the units of the curve per unit of `x`. One reading gives 0.
- **Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `Math::RiceMath::Cheb::Error::EmptySlice` | `values` has no entry | Give at least one entry. |
| `Math::RiceMath::Cheb::Error::TooLarge` | `values` is longer than 4097 entries | Use 4097 entries or fewer. |
| `Math::RiceMath::Cheb::Error::InvalidInput` | A reading is not finite | Give finite numbers. |
| `Math::RiceMath::Cheb::Error::InvalidInput` | `x` is not finite | Give a finite `x`. |

- **Example:**

```perl
my @values = (1, 0, 1);
my $v = barycentric_derivative(\@values, 0.5);
printf "%.6f\n", $v;
```

```text
1.000000
```

- **Method:** It differentiates the barycentric interpolant with the second-kind weights.

### `barycentric_derivative_first`

- **In plain words:** Tells you the slope of a curve between its samples, with no series. Use it when you only have readings at the first-kind points.
- **Call:** `use Math::RiceMath::Cheb qw(barycentric_derivative_first);` then `my $v = barycentric_derivative_first(\@values, $x);` For single precision, call `barycentric_derivative_first_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | array reference of numbers | units of the curve | readings at the first-kind points, rising order | 1 to 4097 entries, each finite |
| `x` | number | none | the point to read | finite. Best for -1 to 1 |

- **Result:** The slope of the curve at `x`, in the units of the curve per unit of `x`. One reading gives 0.
- **Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `Math::RiceMath::Cheb::Error::EmptySlice` | `values` has no entry | Give at least one entry. |
| `Math::RiceMath::Cheb::Error::TooLarge` | `values` is longer than 4097 entries | Use 4097 entries or fewer. |
| `Math::RiceMath::Cheb::Error::InvalidInput` | A reading is not finite | Give finite numbers. |
| `Math::RiceMath::Cheb::Error::InvalidInput` | `x` is not finite | Give a finite `x`. |

- **Example:**

```perl
my @values = (0.75, 0, 0.75);
my $v = barycentric_derivative_first(\@values, 0.5);
printf "%.6f\n", $v;
```

```text
1.000000
```

- **Method:** It differentiates the barycentric interpolant with the first-kind weights.

### `from_fn`

- **In plain words:** Builds a series from a function that you can call. Use it when you know how many terms you want.
- **Call:** `use Math::RiceMath::Cheb qw(from_fn);` then `from_fn($code, $interval, \@coeffs, \@work);` For single precision, call `from_fn_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | code reference | units of the curve | your function. It takes a point and returns a number | finite at each point of the interval |
| `interval` | array reference `[a, b]` | units of t | the range of the series, as `[a, b]` | finite ends, `a` below `b` |
| `coeffs` | array reference of numbers | units of the curve | list to fill. Its length n is the number of terms | 1 to 4097 entries |
| `work` | array reference of numbers | none | spare list | length n or more |

- **Result:** Nothing (`undef`). The n coefficients fill `coeffs`.
- **Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `Math::RiceMath::Cheb::Error::EmptySlice` | `coeffs` has no entry | Give at least one entry. |
| `Math::RiceMath::Cheb::Error::TooLarge` | `coeffs` is longer than 4097 entries | Use 4097 entries or fewer. |
| `Math::RiceMath::Cheb::Error::SliceTooShort` | `work` is too short | Make it as long as Inputs says. |
| `Math::RiceMath::Cheb::Error::InvalidInput` | `f` returned a number that is not finite | Make `f` return finite numbers on the interval. |

- **Example:**

```perl
my @coeffs = (0) x 3;
my @work = (0) x 3;
from_fn( sub { return $_[0] * $_[0] }, [ 0, 2 ], \@coeffs, \@work );
printf "[%s]\n", join ' ', map { sprintf '%.4f', $_ } @coeffs;
```

```text
[1.5000 2.0000 0.5000]
```

- **Method:** It reads `f` at the second-kind points, then converts the readings to coefficients.

### `from_fn_adaptive`

- **In plain words:** Builds a series from a function, and picks the number of terms for you. Use it when you do not know how many terms the function needs.
- **Call:** `use Math::RiceMath::Cheb qw(from_fn_adaptive);` then `my $n = from_fn_adaptive($code, $interval, $tol, \@coeffs, \@work);` For single precision, call `from_fn_adaptive_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | code reference | units of the curve | your function. It takes a point and returns a number | finite at each point of the interval |
| `interval` | array reference `[a, b]` | units of t | the range of the series, as `[a, b]` | finite ends, `a` below `b` |
| `tol` | number | none | the error that you accept, relative to the largest sample | above 0 and below 1 |
| `coeffs` | array reference of numbers | units of the curve | list to fill | 33 entries or more |
| `work` | array reference of numbers | none | spare list | as long as the largest size that fits in `coeffs` |

- **Result:** The number of terms kept, an integer. The coefficients are at the start of `coeffs`. The rest is zero.
- **Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `Math::RiceMath::Cheb::Error::InvalidInput` | `tol` is not finite, or not between 0 and 1 | Give `tol` above 0 and below 1. |
| `Math::RiceMath::Cheb::Error::SliceTooShort` | `coeffs` is too short | Make it as long as Inputs says. |
| `Math::RiceMath::Cheb::Error::SliceTooShort` | `work` is too short | Make it as long as Inputs says. |
| `Math::RiceMath::Cheb::Error::InvalidInput` | `f` returned a number that is not finite | Make `f` return finite numbers. |
| `Math::RiceMath::Cheb::Error::NoConvergence` | No size up to 4097 meets `tol` | Raise `tol`, or split the interval. |

- **Example:**

```perl
my @coeffs = (0) x 33;
my @work = (0) x 33;
my $n = from_fn_adaptive( sub { return $_[0] * $_[0] }, [ 0, 2 ], 1e-10, \@coeffs, \@work );
printf "%d\n", $n;
@coeffs = @coeffs[ 0 .. $n - 1 ];
printf "[%s]\n", join ' ', map { sprintf '%.4f', $_ } @coeffs;
```

```text
3
[1.5000 2.0000 0.5000]
```

- **Method:** It doubles the number of points until the last coefficients are small, then cuts the tail.

### `derivative`

- **In plain words:** Gives you the series of the slope of a curve. Use it when you want to know how fast the curve changes.
- **Call:** `use Math::RiceMath::Cheb qw(derivative);` then `derivative($interval, \@coeffs, \@out);` For single precision, call `derivative_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `interval` | array reference `[a, b]` | units of t | the range of the series, as `[a, b]` | finite ends, `a` below `b` |
| `coeffs` | array reference of numbers | units of the curve | the series, one number for each term | 1 to 4097 entries, each finite |
| `out` | array reference of numbers | units of the curve | list to fill | same length as `coeffs` |

- **Result:** Nothing (`undef`). The slope series fills `out`. Its last entry is zero. The unit is the curve unit per unit of `t`.
- **Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `Math::RiceMath::Cheb::Error::EmptySlice` | `coeffs` has no entry | Give at least one entry. |
| `Math::RiceMath::Cheb::Error::TooLarge` | `coeffs` is longer than 4097 entries | Use 4097 entries or fewer. |
| `Math::RiceMath::Cheb::Error::InvalidInput` | A number in `coeffs` is not finite | Give finite numbers. |
| `Math::RiceMath::Cheb::Error::LengthMismatch` | `out` has the wrong length | Make it the length that Inputs gives. |

- **Example:**

```perl
my @coeffs = (1.5, 2, 0.5);
my @out = (0) x 3;
derivative( [ 0, 2 ], \@coeffs, \@out );
printf "[%s]\n", join ' ', map { sprintf '%.4f', $_ } @out;
```

```text
[2.0000 2.0000 0.0000]
```

- **Method:** It uses the recurrence for the coefficients of a derivative, then scales by the half width.

### `integral`

- **In plain words:** Gives you the series of the area under a curve, counted from the left end. Use it when you want a running total.
- **Call:** `use Math::RiceMath::Cheb qw(integral);` then `integral($interval, \@coeffs, \@out);` For single precision, call `integral_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `interval` | array reference `[a, b]` | units of t | the range of the series, as `[a, b]` | finite ends, `a` below `b` |
| `coeffs` | array reference of numbers | units of the curve | the series, one number for each term | 1 to 4097 entries, each finite |
| `out` | array reference of numbers | units of the curve | list to fill | one more than `coeffs` |

- **Result:** Nothing (`undef`). The area series fills `out`. The area at the left end is zero.
- **Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `Math::RiceMath::Cheb::Error::EmptySlice` | `coeffs` has no entry | Give at least one entry. |
| `Math::RiceMath::Cheb::Error::TooLarge` | `coeffs` is longer than 4097 entries | Use 4097 entries or fewer. |
| `Math::RiceMath::Cheb::Error::InvalidInput` | A number in `coeffs` is not finite | Give finite numbers. |
| `Math::RiceMath::Cheb::Error::LengthMismatch` | `out` has the wrong length | Make it the length that Inputs gives. |

- **Example:**

```perl
my @coeffs = (1.5, 2, 0.5);
my @out = (0) x 4;
integral( [ 0, 2 ], \@coeffs, \@out );
printf "[%s]\n", join ' ', map { sprintf '%.4f', $_ } @out;
```

```text
[0.8333 1.2500 0.5000 0.0833]
```

- **Method:** It uses the recurrence for the coefficients of an integral, then scales by the half width.

### `definite_integral`

- **In plain words:** Tells you the total area under a curve from its left end to its right end. Use it when you want one number, not a series.
- **Call:** `use Math::RiceMath::Cheb qw(definite_integral);` then `my $v = definite_integral($interval, \@coeffs);` For single precision, call `definite_integral_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `interval` | array reference `[a, b]` | units of t | the range of the series, as `[a, b]` | finite ends, `a` below `b` |
| `coeffs` | array reference of numbers | units of the curve | the series, one number for each term | 1 to 4097 entries, each finite |

- **Result:** The area from `a` to `b`, type `T`. Its unit is the curve unit times the unit of `t`.
- **Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `Math::RiceMath::Cheb::Error::EmptySlice` | `coeffs` has no entry | Give at least one entry. |
| `Math::RiceMath::Cheb::Error::TooLarge` | `coeffs` is longer than 4097 entries | Use 4097 entries or fewer. |
| `Math::RiceMath::Cheb::Error::InvalidInput` | A number in `coeffs` is not finite | Give finite numbers. |

- **Example:**

```perl
my @coeffs = (1.5, 2, 0.5);
my $v = definite_integral([0, 2], \@coeffs);
printf "%.6f\n", $v;
```

```text
2.666667
```

- **Method:** It adds the known area of each even term and scales by the half width.

### `derivative_at`

- **In plain words:** Tells you the slope of a curve at one point, with no need to build the slope series first.
- **Call:** `use Math::RiceMath::Cheb qw(derivative_at);` then `my $v = derivative_at($interval, \@coeffs, $t);` For single precision, call `derivative_at_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `interval` | array reference `[a, b]` | units of t | the range of the series, as `[a, b]` | finite ends, `a` below `b` |
| `coeffs` | array reference of numbers | units of the curve | the series, one number for each term | 1 to 4097 entries, each finite |
| `t` | number | units of the interval | the point to read | finite |

- **Result:** The slope at `t`, in the curve unit per unit of `t`.
- **Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `Math::RiceMath::Cheb::Error::EmptySlice` | `coeffs` has no entry | Give at least one entry. |
| `Math::RiceMath::Cheb::Error::TooLarge` | `coeffs` is longer than 4097 entries | Use 4097 entries or fewer. |
| `Math::RiceMath::Cheb::Error::InvalidInput` | A number in `coeffs` is not finite | Give finite numbers. |
| `Math::RiceMath::Cheb::Error::InvalidInput` | `t` is not finite | Give a finite `t`. |

- **Example:**

```perl
my @coeffs = (1.5, 2, 0.5);
my $v = derivative_at([0, 2], \@coeffs, 1.5);
printf "%.6f\n", $v;
```

```text
3.000000
```

- **Method:** It runs a Clenshaw-type loop on the slope series, then divides by the half width.

### `derivative_n`

- **In plain words:** Gives you the series of the m-th slope of a curve. Use it when you want the rate of change of the rate of change.
- **Call:** `use Math::RiceMath::Cheb qw(derivative_n);` then `derivative_n($interval, \@coeffs, $m, \@out);` For single precision, call `derivative_n_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `interval` | array reference `[a, b]` | units of t | the range of the series, as `[a, b]` | finite ends, `a` below `b` |
| `coeffs` | array reference of numbers | units of the curve | the series, one number for each term | 1 to 4097 entries, each finite |
| `m` | integer | none | the order of the derivative | 0 or more |
| `out` | array reference of numbers | units of the curve | list to fill | same length as `coeffs` |

- **Result:** Nothing (`undef`). The coefficients of the m-th derivative fill `out`. If `m` is not below the length of `coeffs`, `out` is all zero.
- **Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `Math::RiceMath::Cheb::Error::EmptySlice` | `coeffs` has no entry | Give at least one entry. |
| `Math::RiceMath::Cheb::Error::TooLarge` | `coeffs` is longer than 4097 entries | Use 4097 entries or fewer. |
| `Math::RiceMath::Cheb::Error::InvalidInput` | A number in `coeffs` is not finite | Give finite numbers. |
| `Math::RiceMath::Cheb::Error::LengthMismatch` | `out` has the wrong length | Make it the length that Inputs gives. |
| `Math::RiceMath::Cheb::Error::InvalidInput` | `m` is negative | Give `m` of 0 or more. |

- **Example:**

```perl
my @coeffs = (1.5, 2, 0.5);
my @out = (0) x 3;
derivative_n( [ 0, 2 ], \@coeffs, 2, \@out );
printf "[%s]\n", join ' ', map { sprintf '%.4f', $_ } @out;
```

```text
[2.0000 0.0000 0.0000]
```

- **Method:** It applies the recurrence of `derivative` m times.

### `integral_between`

- **In plain words:** Tells you the area under a curve between two points that you choose. Use it when you want the area of a part of the range.
- **Call:** `use Math::RiceMath::Cheb qw(integral_between);` then `my $area = integral_between($interval, \@coeffs, $u, $v);` For single precision, call `integral_between_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `interval` | array reference `[a, b]` | units of t | the range of the series, as `[a, b]` | finite ends, `a` below `b` |
| `coeffs` | array reference of numbers | units of the curve | the series, one number for each term | 1 to 4097 entries, each finite |
| `u` | number | units of the interval | start of the range | finite |
| `v` | number | units of the interval | end of the range | finite |

- **Result:** The area from `u` to `v`, type `T`. Its unit is the curve unit times the unit of `t`.
- **Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `Math::RiceMath::Cheb::Error::EmptySlice` | `coeffs` has no entry | Give at least one entry. |
| `Math::RiceMath::Cheb::Error::TooLarge` | `coeffs` is longer than 4097 entries | Use 4097 entries or fewer. |
| `Math::RiceMath::Cheb::Error::InvalidInput` | A number in `coeffs` is not finite | Give finite numbers. |
| `Math::RiceMath::Cheb::Error::InvalidInput` | `u` is not finite | Give a finite `u`. |
| `Math::RiceMath::Cheb::Error::InvalidInput` | `v` is not finite | Give a finite `v`. |

- **Example:**

```perl
my @coeffs = (1.5, 2, 0.5);
my $v = integral_between([0, 2], \@coeffs, 0, 1);
printf "%.6f\n", $v;
```

```text
0.333333
```

- **Method:** It reads the area series at the two points with a Clenshaw-type loop and subtracts.

### `clenshaw_curtis_weights`

- **In plain words:** Gives you the fixed numbers for an area rule on n second-kind points. Multiply each reading by its weight and add them up to get the area under the curve from -1 to 1.
- **Call:** `use Math::RiceMath::Cheb qw(clenshaw_curtis_weights);` then `clenshaw_curtis_weights(\@out);` For single precision, call `clenshaw_curtis_weights_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `out` | array reference of numbers | none | list to fill. Its length n is the number of points. | 1 to 4097 entries |

- **Result:** Nothing (`undef`). The n weights for the second-kind points fill `out`. They have no unit.
- **Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `Math::RiceMath::Cheb::Error::EmptySlice` | `out` has no entry | Give at least one entry. |
| `Math::RiceMath::Cheb::Error::TooLarge` | `out` is longer than 4097 entries | Use 4097 entries or fewer. |

- **Example:**

```perl
my @out = (0) x 3;
clenshaw_curtis_weights(\@out);
printf "[%s]\n", join ' ', map { sprintf '%.4f', $_ } @out;
```

```text
[0.3333 1.3333 0.3333]
```

- **Method:** It uses the closed formula of the Clenshaw-Curtis rule.

### `fejer_weights`

- **In plain words:** Gives you the fixed numbers for an area rule on n first-kind points. Multiply each reading by its weight and add them up to get the area under the curve from -1 to 1.
- **Call:** `use Math::RiceMath::Cheb qw(fejer_weights);` then `fejer_weights(\@out);` For single precision, call `fejer_weights_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `out` | array reference of numbers | none | list to fill. Its length n is the number of points. | 1 to 4097 entries |

- **Result:** Nothing (`undef`). The n weights for the first-kind points fill `out`. They have no unit.
- **Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `Math::RiceMath::Cheb::Error::EmptySlice` | `out` has no entry | Give at least one entry. |
| `Math::RiceMath::Cheb::Error::TooLarge` | `out` is longer than 4097 entries | Use 4097 entries or fewer. |

- **Example:**

```perl
my @out = (0) x 3;
fejer_weights(\@out);
printf "[%s]\n", join ' ', map { sprintf '%.4f', $_ } @out;
```

```text
[0.4444 1.1111 0.4444]
```

- **Method:** It uses the closed formula of the first rule of Fejer.

### `series_add`

- **In plain words:** Adds two series. Use it when you add two curves that live on the same interval.
- **Call:** `use Math::RiceMath::Cheb qw(series_add);` then `series_add(\@a, \@b, \@out);` For single precision, call `series_add_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | array reference of numbers | units of the curve | the series, one number for each term | 1 to 4097 entries, each finite |
| `b` | array reference of numbers | units of the curve | the series, one number for each term | 1 to 4097 entries, each finite |
| `out` | array reference of numbers | units of the curve | list to fill | the length of the longer input |

- **Result:** Nothing (`undef`). The sum fills `out`.
- **Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `Math::RiceMath::Cheb::Error::EmptySlice` | `a` has no entry | Give at least one entry. |
| `Math::RiceMath::Cheb::Error::TooLarge` | `a` is longer than 4097 entries | Use 4097 entries or fewer. |
| `Math::RiceMath::Cheb::Error::InvalidInput` | A number in `a` is not finite | Give finite numbers. |
| `Math::RiceMath::Cheb::Error::EmptySlice` | `b` has no entry | Give at least one entry. |
| `Math::RiceMath::Cheb::Error::TooLarge` | `b` is longer than 4097 entries | Use 4097 entries or fewer. |
| `Math::RiceMath::Cheb::Error::InvalidInput` | A number in `b` is not finite | Give finite numbers. |
| `Math::RiceMath::Cheb::Error::LengthMismatch` | `out` has the wrong length | Make it the length that Inputs gives. |

- **Example:**

```perl
my @a = (1, 2);
my @b = (0.5, 0.5, 1);
my @out = (0) x 3;
series_add(\@a, \@b, \@out);
printf "[%s]\n", join ' ', map { sprintf '%.4f', $_ } @out;
```

```text
[1.5000 2.5000 1.0000]
```

- **Method:** It adds the coefficients one by one. A missing coefficient counts as zero.

### `series_multiply`

- **In plain words:** Multiplies two series. Use it when you multiply two curves that live on the same interval.
- **Call:** `use Math::RiceMath::Cheb qw(series_multiply);` then `series_multiply(\@a, \@b, \@out);` For single precision, call `series_multiply_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | array reference of numbers | units of the curve | the series, one number for each term | 1 to 4097 entries, each finite |
| `b` | array reference of numbers | units of the curve | the series, one number for each term | 1 to 4097 entries, each finite |
| `out` | array reference of numbers | units of the curve | list to fill | 1 to 4097 entries. Use the length of `a` plus the length of `b` minus 1 to keep every term |

- **Result:** Nothing (`undef`). The product fills `out`. Terms that do not fit are dropped.
- **Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `Math::RiceMath::Cheb::Error::EmptySlice` | `a` has no entry | Give at least one entry. |
| `Math::RiceMath::Cheb::Error::TooLarge` | `a` is longer than 4097 entries | Use 4097 entries or fewer. |
| `Math::RiceMath::Cheb::Error::InvalidInput` | A number in `a` is not finite | Give finite numbers. |
| `Math::RiceMath::Cheb::Error::EmptySlice` | `b` has no entry | Give at least one entry. |
| `Math::RiceMath::Cheb::Error::TooLarge` | `b` is longer than 4097 entries | Use 4097 entries or fewer. |
| `Math::RiceMath::Cheb::Error::InvalidInput` | A number in `b` is not finite | Give finite numbers. |
| `Math::RiceMath::Cheb::Error::EmptySlice` | `out` has no entry | Give at least one entry. |
| `Math::RiceMath::Cheb::Error::TooLarge` | `out` is longer than 4097 entries | Use 4097 entries or fewer. |

- **Example:**

```perl
my @a = (1, 1);
my @b = (1, 1);
my @out = (0) x 3;
series_multiply(\@a, \@b, \@out);
printf "[%s]\n", join ' ', map { sprintf '%.4f', $_ } @out;
```

```text
[1.5000 2.0000 0.5000]
```

- **Method:** It uses the rule that the product of two Chebyshev terms is half the sum of two terms.

### `series_multiply_x`

- **In plain words:** Multiplies a series by the plain variable x. Use it to shift the terms of a series up by one place.
- **Call:** `use Math::RiceMath::Cheb qw(series_multiply_x);` then `series_multiply_x(\@coeffs, \@out);` For single precision, call `series_multiply_x_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `coeffs` | array reference of numbers | units of the curve | the series, one number for each term | 1 to 4097 entries, each finite |
| `out` | array reference of numbers | units of the curve | list to fill | one more than `coeffs` |

- **Result:** Nothing (`undef`). The series of `x` times the input fills `out`.
- **Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `Math::RiceMath::Cheb::Error::EmptySlice` | `coeffs` has no entry | Give at least one entry. |
| `Math::RiceMath::Cheb::Error::TooLarge` | `coeffs` is longer than 4097 entries | Use 4097 entries or fewer. |
| `Math::RiceMath::Cheb::Error::InvalidInput` | A number in `coeffs` is not finite | Give finite numbers. |
| `Math::RiceMath::Cheb::Error::LengthMismatch` | `out` has the wrong length | Make it the length that Inputs gives. |

- **Example:**

```perl
my @coeffs = (1, 1);
my @out = (0) x 3;
series_multiply_x( \@coeffs, \@out );
printf "[%s]\n", join ' ', map { sprintf '%.4f', $_ } @out;
```

```text
[0.5000 1.0000 0.5000]
```

- **Method:** It uses the rule that x times a Chebyshev term is half the sum of its two neighbours.

### `series_from_monomial`

- **In plain words:** Turns a list of plain powers of x (a + b x + c x squared and so on) into a Chebyshev series. Large lists can lose accuracy.
- **Call:** `use Math::RiceMath::Cheb qw(series_from_monomial);` then `series_from_monomial(\@a, \@out);` For single precision, call `series_from_monomial_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | array reference of numbers | units of the curve | the series, one number for each term | 1 to 4097 entries, each finite |
| `out` | array reference of numbers | units of the curve | list to fill | same length as `a` |

- **Result:** Nothing (`undef`). The Chebyshev coefficients fill `out`.
- **Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `Math::RiceMath::Cheb::Error::EmptySlice` | `a` has no entry | Give at least one entry. |
| `Math::RiceMath::Cheb::Error::TooLarge` | `a` is longer than 4097 entries | Use 4097 entries or fewer. |
| `Math::RiceMath::Cheb::Error::InvalidInput` | A number in `a` is not finite | Give finite numbers. |
| `Math::RiceMath::Cheb::Error::LengthMismatch` | `out` has the wrong length | Make it the length that Inputs gives. |

- **Example:**

```perl
my @a = (0, 0, 1);
my @out = (0) x 3;
series_from_monomial( \@a, \@out );
printf "[%s]\n", join ' ', map { sprintf '%.4f', $_ } @out;
```

```text
[0.5000 0.0000 0.5000]
```

- **Method:** It expands each power of x with the Chebyshev recurrence.

### `series_to_monomial`

- **In plain words:** Turns a Chebyshev series into a list of plain powers of x (a + b x + c x squared and so on).
- **Call:** `use Math::RiceMath::Cheb qw(series_to_monomial);` then `series_to_monomial(\@coeffs, \@out, \@work);` For single precision, call `series_to_monomial_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `coeffs` | array reference of numbers | units of the curve | the series, one number for each term | 1 to 4097 entries, each finite |
| `out` | array reference of numbers | units of the curve | list to fill | same length as `coeffs` |
| `work` | array reference of numbers | none | spare list | twice the length of `coeffs` or more |

- **Result:** Nothing (`undef`). The coefficients of the powers of x fill `out`.
- **Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `Math::RiceMath::Cheb::Error::EmptySlice` | `coeffs` has no entry | Give at least one entry. |
| `Math::RiceMath::Cheb::Error::TooLarge` | `coeffs` is longer than 4097 entries | Use 4097 entries or fewer. |
| `Math::RiceMath::Cheb::Error::InvalidInput` | A number in `coeffs` is not finite | Give finite numbers. |
| `Math::RiceMath::Cheb::Error::LengthMismatch` | `out` has the wrong length | Make it the length that Inputs gives. |
| `Math::RiceMath::Cheb::Error::SliceTooShort` | `work` is too short | Make it as long as Inputs says. |

- **Example:**

```perl
my @coeffs = (0.5, 0, 0.5);
my @out = (0) x 3;
my @work = (0) x 6;
series_to_monomial( \@coeffs, \@out, \@work );
printf "[%s]\n", join ' ', map { sprintf '%.4f', $_ } @out;
```

```text
[0.0000 0.0000 1.0000]
```

- **Method:** It runs the Chebyshev recurrence and collects the powers of x.

### `series_quotient`

- **In plain words:** Divides one series by another. Use it when you need the curve a divided by the curve b. Both live on -1 to 1.
- **Call:** `use Math::RiceMath::Cheb qw(series_quotient);` then `series_quotient(\@a, \@b, \@coeffs, \@work);` For single precision, call `series_quotient_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | array reference of numbers | units of the curve | the series, one number for each term | 1 to 4097 entries, each finite |
| `b` | array reference of numbers | units of the curve | the series, one number for each term | 1 to 4097 entries, each finite |
| `coeffs` | array reference of numbers | none | list to fill. Its length n is the number of terms | 1 to 4097 entries |
| `work` | array reference of numbers | none | spare list | twice n or more |

- **Result:** Nothing (`undef`). The n coefficients fill `coeffs`.
- **Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `Math::RiceMath::Cheb::Error::EmptySlice` | `a` has no entry | Give at least one entry. |
| `Math::RiceMath::Cheb::Error::TooLarge` | `a` is longer than 4097 entries | Use 4097 entries or fewer. |
| `Math::RiceMath::Cheb::Error::InvalidInput` | A number in `a` is not finite | Give finite numbers. |
| `Math::RiceMath::Cheb::Error::EmptySlice` | `b` has no entry | Give at least one entry. |
| `Math::RiceMath::Cheb::Error::TooLarge` | `b` is longer than 4097 entries | Use 4097 entries or fewer. |
| `Math::RiceMath::Cheb::Error::InvalidInput` | A number in `b` is not finite | Give finite numbers. |
| `Math::RiceMath::Cheb::Error::EmptySlice` | `coeffs` has no entry | Give at least one entry. |
| `Math::RiceMath::Cheb::Error::TooLarge` | `coeffs` is longer than 4097 entries | Use 4097 entries or fewer. |
| `Math::RiceMath::Cheb::Error::SliceTooShort` | `work` is too short | Make it as long as Inputs says. |
| `Math::RiceMath::Cheb::Error::InvalidInput` | `b` is zero at a point, or a quotient is not finite | Give a `b` that has no zero on -1 to 1. |

- **Example:**

```perl
my @a = (0, 1);
my @b = (2);
my @coeffs = (0) x 3;
my @work = (0) x 6;
series_quotient(\@a, \@b, \@coeffs, \@work);
printf "[%s]\n", join ' ', map { sprintf '%.4f', $_ } @coeffs;
```

```text
[0.0000 0.5000 0.0000]
```

- **Method:** It reads a and b at the second-kind points, divides the readings, and converts the result to coefficients.

### `series_compose`

- **In plain words:** Puts one series inside another, to give f of g of x. Use it to chain two curves. The series g must stay between -1 and 1.
- **Call:** `use Math::RiceMath::Cheb qw(series_compose);` then `series_compose(\@f, \@g, \@coeffs, \@work);` For single precision, call `series_compose_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | array reference of numbers | units of the curve | the series, one number for each term | 1 to 4097 entries, each finite |
| `g` | array reference of numbers | units of the curve | the series, one number for each term | 1 to 4097 entries, each finite |
| `coeffs` | array reference of numbers | none | list to fill. Its length n is the number of terms | 1 to 4097 entries |
| `work` | array reference of numbers | none | spare list | twice n or more |

- **Result:** Nothing (`undef`). The n coefficients fill `coeffs`.
- **Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `Math::RiceMath::Cheb::Error::EmptySlice` | `f` has no entry | Give at least one entry. |
| `Math::RiceMath::Cheb::Error::TooLarge` | `f` is longer than 4097 entries | Use 4097 entries or fewer. |
| `Math::RiceMath::Cheb::Error::InvalidInput` | A number in `f` is not finite | Give finite numbers. |
| `Math::RiceMath::Cheb::Error::EmptySlice` | `g` has no entry | Give at least one entry. |
| `Math::RiceMath::Cheb::Error::TooLarge` | `g` is longer than 4097 entries | Use 4097 entries or fewer. |
| `Math::RiceMath::Cheb::Error::InvalidInput` | A number in `g` is not finite | Give finite numbers. |
| `Math::RiceMath::Cheb::Error::EmptySlice` | `coeffs` has no entry | Give at least one entry. |
| `Math::RiceMath::Cheb::Error::TooLarge` | `coeffs` is longer than 4097 entries | Use 4097 entries or fewer. |
| `Math::RiceMath::Cheb::Error::SliceTooShort` | `work` is too short | Make it as long as Inputs says. |
| `Math::RiceMath::Cheb::Error::InvalidInput` | `g` leaves the range -1 to 1, or is not finite | Scale `g` to stay inside -1 to 1. |

- **Example:**

```perl
my @f = (0.5, 0, 0.5);
my @g = (0, 0.5);
my @coeffs = (0) x 3;
my @work = (0) x 6;
series_compose(\@f, \@g, \@coeffs, \@work);
printf "[%s]\n", join ' ', map { sprintf '%.4f', $_ } @coeffs;
```

```text
[0.1250 -0.0000 0.1250]
```

- **Method:** It reads f of g at the second-kind points and converts the readings to coefficients.

### `hessenberg_eigenvalues`

- **In plain words:** Finds the eigenvalues of a square table of numbers that has zeros below its first lower diagonal. Use it when you already have such a table.
- **Call:** `use Math::RiceMath::Cheb qw(hessenberg_eigenvalues);` then `hessenberg_eigenvalues(\@h, $n, \@re, \@im);` For single precision, call `hessenberg_eigenvalues_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `h` | array reference of numbers | none | the table, n times n numbers, row by row. The function changes it | finite on and above the first lower diagonal |
| `n` | integer | none | the size | 1 to 256 |
| `re` | array reference of numbers | none | list for the real parts | length n |
| `im` | array reference of numbers | none | list for the imaginary parts | length n |

- **Result:** Nothing (`undef`). The real parts fill `re`. The imaginary parts fill `im`.
- **Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `Math::RiceMath::Cheb::Error::TooLarge` | `n` is longer than 4097 entries | Use 4097 entries or fewer. |
| `Math::RiceMath::Cheb::Error::LengthMismatch` | `h` has the wrong length | Make it the length that Inputs gives. |
| `Math::RiceMath::Cheb::Error::InvalidInput` | A number is not finite | Give finite numbers. |
| `Math::RiceMath::Cheb::Error::NoConvergence` | The iteration did not finish in 30 times n steps | Check the table. |

- **Example:**

```perl
my @h = (2, 1, 0, 3);
my @re = (0) x 2;
my @im = (0) x 2;
hessenberg_eigenvalues( \@h, 2, \@re, \@im );
printf "[%s]\n", join ' ', map { sprintf '%.4f', $_ } @re;
printf "[%s]\n", join ' ', map { sprintf '%.4f', $_ } @im;
```

```text
[2.0000 3.0000]
[0.0000 0.0000]
```

- **Method:** It uses the shifted QR method.

### `roots`

- **In plain words:** Finds the places where a curve equals zero. Use it when you ask where a value reaches a level. Subtract the level from the series first.
- **Call:** `use Math::RiceMath::Cheb qw(roots);` then `my $count = roots($interval, \@coeffs, \@out, \@work);` For single precision, call `roots_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `interval` | array reference `[a, b]` | units of t | the range of the series, as `[a, b]` | finite ends, `a` below `b` |
| `coeffs` | array reference of numbers | units of the curve | the series, one number for each term | 1 to 4097 entries, each finite |
| `out` | array reference of numbers | units of the interval | list to fill | d entries or more. d is the degree |
| `work` | array reference of numbers | none | spare list | d times d plus 2 times d entries or more |

- **Result:** The number of real roots found, an integer. The roots are at the start of `out`, in rising order, in the units of the interval.
- **Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `Math::RiceMath::Cheb::Error::EmptySlice` | `coeffs` has no entry | Give at least one entry. |
| `Math::RiceMath::Cheb::Error::TooLarge` | `coeffs` is longer than 4097 entries | Use 4097 entries or fewer. |
| `Math::RiceMath::Cheb::Error::InvalidInput` | A number in `coeffs` is not finite | Give finite numbers. |
| `Math::RiceMath::Cheb::Error::TooLarge` | The degree is above 256 | Cut the series, or split the interval. |
| `Math::RiceMath::Cheb::Error::SliceTooShort` | `out` is too short | Make it as long as Inputs says. |
| `Math::RiceMath::Cheb::Error::SliceTooShort` | `work` is too short | Make it as long as Inputs says. |
| `Math::RiceMath::Cheb::Error::NoConvergence` | The eigenvalue step did not finish | Check the series. |

- **Example:**

```perl
my @coeffs = (0.25, 0, 0.5);
my @out = (0) x 2;
my @work = (0) x 8;
my $n = roots( [ -1, 1 ], \@coeffs, \@out, \@work );
printf "%d\n", $n;
@out = @out[ 0 .. $n - 1 ];
printf "[%s]\n", join ' ', map { sprintf '%.4f', $_ } @out;
```

```text
2
[-0.5000 0.5000]
```

- **Method:** It builds a small table from the series and finds its eigenvalues. It keeps the real ones inside the interval.

### `series_extrema`

- **In plain words:** Finds the lowest and the highest value of a curve on its interval, and the places where they happen.
- **Call:** `use Math::RiceMath::Cheb qw(series_extrema);` then `my $e = series_extrema($interval, \@coeffs, \@work);` For single precision, call `series_extrema_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `interval` | array reference `[a, b]` | units of t | the range of the series, as `[a, b]` | finite ends, `a` below `b` |
| `coeffs` | array reference of numbers | units of the curve | the series, one number for each term | 1 to 4097 entries, each finite |
| `work` | array reference of numbers | none | spare list | n plus d times d plus 2 times d entries or more. n is the length of `coeffs`, d the degree |

- **Result:** Four numbers: the place of the smallest value, the smallest value, the place of the largest value, the largest value. It returns an array reference. When two places give an equal value, the smaller place wins.
- **Errors:**

| Error | Cause | What to correct |
|---|---|---|
| `Math::RiceMath::Cheb::Error::EmptySlice` | `coeffs` has no entry | Give at least one entry. |
| `Math::RiceMath::Cheb::Error::TooLarge` | `coeffs` is longer than 4097 entries | Use 4097 entries or fewer. |
| `Math::RiceMath::Cheb::Error::InvalidInput` | A number in `coeffs` is not finite | Give finite numbers. |
| `Math::RiceMath::Cheb::Error::SliceTooShort` | `work` is too short | Make it as long as Inputs says. |
| `Math::RiceMath::Cheb::Error::NoConvergence` | The root step did not finish | Check the series. |

- **Example:**

```perl
my @coeffs = (0.5, 0, 0.5);
my @work = (0) x 11;
my $e = series_extrema( [ -1, 1 ], \@coeffs, \@work );
my @e = @{$e};
printf "[%s]\n", join ' ', map { sprintf '%.4f', $_ } @e;
```

```text
[0.0000 0.0000 -1.0000 1.0000]
```

- **Method:** It compares the values at the two ends and at the real roots of the slope series.

Not in this language: none. Perl has no `Interval` type and no `Version` function. Use `[a, b]` for an interval. `$Math::RiceMath::Cheb::VERSION` is the version of the module.

## Errors

A nonzero status of the C library throws an object. Its class is a subclass of `Math::RiceMath::Cheb::Error`. Catch it with `eval`. Save `$@` at once, then test it with `ref` and `->isa`.

```perl
my $ok    = eval { eval_series( [], 0 ); 1 };
my $error = $@;
if ( !$ok && ref $error && $error->isa('Math::RiceMath::Cheb::Error::EmptySlice') ) {
    print $error->kind_name, ' at ', $error->field, "\n";
}
```

The class names start with `Math::RiceMath::Cheb::Error::`.

| Subclass | Kind | Meaning |
|---|---|---|
| InvalidInput | 1 | Input is outside its domain |
| TooLarge | 2 | Length or order exceeds a limit |
| LengthMismatch | 3 | Array lengths differ |
| SliceTooShort | 4 | Output or work array is too short |
| EmptySlice | 5 | An array is empty |
| NoConvergence | 6 | The method did not converge |
| NullPointer | 7 | C received a null pointer with a positive length |
| Panic | 8 | C caught a Rust panic |
| UnknownError | 9 | Unknown C error |
| LibraryNotFound | No C call | Shared library is missing |

Methods of the error object: `status`, `kind`, `kind_name`, `field`, `reason`, `position`, `expected`, `found`, `index`, `expected_value`, `found_value` and `message`.
- `field` is the name of the argument in the Rust core, such as `coeffs`.
- `position` is the zero-based place of the argument in the C call, or -1.
- A detail number that the C library did not set is `undef`.
- The text of the object is its `message`.
- `LibraryNotFound` has a message with the selected path and the default path.
- A callback that dies is caught before it crosses into C. The module throws the same exception again after the C call. It can be a string or an object.
- A wrong number of arguments throws a text error before the C call.

## Number types

- Perl numbers are double precision. The plain names use `double` in C. The `_f32` names use `float` in C.
- A series has 1 to 4097 terms. A degree is at most 256 (`MAX_LEN` is 4097 and `MAX_ORDER` is 256).
- Points and values use rising point order.

## Accuracy

The module copies Perl arrays into C arrays and calls the Rust core. For equal input bits and equal callback values, the results have the bits of the Rust core.
The Rust validation has 42 entries (21 routines, each in `f64` and `f32`) and 3047 reference rows. Each row compares a Rust result with a value that was calculated at 60 digits. The report gives the largest error divided by its bound. A value of at most 1 passes. The largest value is 0.6723.
The Perl tests replay the same rows and check the bits, the status codes and the detail fields. These checks cover the reference inputs only. They are not error guarantees for all inputs. See the [validation report](https://github.com/ricemath/ricemath-cheb/blob/main/docs/validation-report.json).

## Release notes

Newest first. Only what a Perl user can see:

- **Unreleased.** The Perl module `Math::RiceMath::Cheb` is in `perl/lib/`. It is in this repository only. It is not on CPAN. Build it from a checkout.
- **Unreleased.** This page gives a plain-language section for every function.

The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-cheb/blob/main/CHANGELOG.md).

## Help

Report a problem or ask a question on the [issues page](https://github.com/ricemath/ricemath-cheb/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-cheb/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-cheb/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

## Technical notes

FFI::Platypus calls the shared C library without a Perl extension build.
It is the only runtime dependency of this binding.
The Rust core supplies the numeric routines through [the C API](c-api.md).
The binding copies Perl arrays into C arrays. On success, it copies writable
arrays back. Each call has its own result, error detail, and callback storage.
For equal input bits and callback values, the results have the Rust core bits.
The `_f32` forms round inputs and callback results to C `float`.

To build a local tarball, run these commands in a copy of `perl/`. They do not publish it. Tests need Test2::V0.

```sh
perl Makefile.PL
make distcheck
make dist
```

Perl omits the C result pointers, the callback context and the final detail argument. For output sizes, work lengths and input limits, see [the C routine table](https://github.com/ricemath/ricemath-cheb/blob/main/docs/c-api.md#routines). `series_extrema` supplies its own four-element output array and returns it. `hessenberg_eigenvalues` also changes `h`.

Run `tools/gate.sh` from the repository root. Its last line must be `GATE GREEN`.
The Perl steps are:

- `perl -Iperl/lib -c` on every Perl source, and `podchecker` on the modules.
- `perlcritic --profile perl/.perlcriticrc` at severity 3.
- `perltidy --profile=perl/.perltidyrc -st` with no output change.
- Build the C library and emit the Rust reference results.
- Run `prove -I perl/lib -r perl/t` with `RICEMATH_CHEB_LIB` and
  `RICEMATH_CHEB_RESULTS` set to the library and reference result paths.

The gate reports a skip if a lint tool, FFI::Platypus, or Test2::V0 is missing.
A lint exception must use `## no critic (Policy::Name) -- reason`.
`perl/t/10-replay.t` checks reference bits, status codes, and detail fields.
`perl/t/20-docs.t` checks the script, each output line, and all exported names.
`perl/t/21-dist.t` copies `perl/` to a temporary directory outside the checkout.
It runs `perl Makefile.PL`, `make distcheck`, and `make dist` there, then checks
the tarball members. It skips with a reason when `make` is missing.
It leaves no dist files in the checkout.
