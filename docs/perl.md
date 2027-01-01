# Math::RiceMath::Cheb, for Perl

**Languages:** [Rust](https://github.com/ricemath/ricemath-cheb/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-cheb/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-cheb/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-cheb/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-cheb/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-cheb/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-cheb/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-cheb/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-cheb/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-cheb/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-cheb/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-cheb/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-cheb/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-cheb/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-cheb/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-cheb/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-cheb/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-cheb/blob/main/vb/README.md)

Many real problems need a smooth curve, for example the path of a heated metal bar or the load on a beam. A computer cannot store a whole curve. This library stores a curve as a short list of numbers. We call that list a Chebyshev series. From the list, you can read the curve at any point, find where it crosses zero, and find its slope and its area. Engineers and scientists use it when they know a function at some points and want fast, accurate answers between those points. Example: you measure the temperature of a bar at 9 places. The library turns the 9 readings into a series. Then it tells you the temperature at any place on the bar, and the place where it reaches 50 degrees.

The Perl module `Math::RiceMath::Cheb` has all 34 routines of the Rust crate `ricemath-cheb`, each in an `f64` form and an `_f32` form. It calls the C library of this repository through FFI::Platypus.

## Install

Install the module with `cpanm Math::RiceMath::Cheb`.

If the registry does not have this version, build it from the source:

Run these steps from a copy of this repository:

```sh
cargo build --release -p ricemath-cheb-capi
export PERL5LIB=$PWD/perl/lib
export RICEMATH_CHEB_LIB=$PWD/target/release/libricemath_cheb_capi.so
```

Use `libricemath_cheb_capi.dylib` on macOS. The section "Build from a checkout" below gives more detail.

`cpanm` installs the C library `libricemath_cheb_capi` through Alien::RiceMath. To use another build, download a prebuilt library from the [releases page](https://github.com/ricemath/ricemath-cheb/releases). Then do one of these:

- Set `RICEMATH_CHEB_LIB` to the full path of the library file.
- Or install the library in a system directory, so the loader finds it.

- Versions: Perl 5.20 or later and FFI::Platypus 2.00 or later.
- Platforms: Linux and macOS.

**Build from a checkout.** Use this path to build the C library yourself. It needs a Rust toolchain:

```sh
git clone https://github.com/ricemath/ricemath-cheb
cd ricemath-cheb
cargo build --offline --locked -j 2 --release -p ricemath-cheb-capi
perl -Iperl/lib perl/examples/example.pl
```

- The loader reads `target/release/libricemath_cheb_capi.so` on Linux and `target/release/libricemath_cheb_capi.dylib` on macOS.
- To use another library file, set `RICEMATH_CHEB_LIB` to its full path.
- Add `-Iperl/lib` to your `perl` command, or add `perl/lib` to `PERL5LIB`.
- Import line: `use Math::RiceMath::Cheb qw(eval_series);`. No function is exported by default.

## Quick start

A program that gets results and then shows an error. It makes points, builds the series of t squared on [0, 2], reads it, integrates it, finds a root, and catches an error. It is the file [perl/examples/example.pl](https://github.com/ricemath/ricemath-cheb/blob/main/perl/examples/example.pl):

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

A shorter program that shows the error object:

```perl
package main;
use strict;
use warnings;
use Math::RiceMath::Cheb qw(eval_series);

my $ok    = eval { eval_series( [], 0 ); 1 };
my $error = $@;
print 'class: ', ref $error, "\n";
print 'kind: ',  $error->kind,   "\n";
print 'field: ', $error->field,  "\n";
print 'status: ', $error->status, "\n";
```

```text
class: Math::RiceMath::Cheb::Error::EmptySlice
kind: 5
field: coeffs
status: 261
```

## Functions

Request a name with `use Math::RiceMath::Cheb qw(eval_series);`. `$Math::RiceMath::Cheb::VERSION` is the version of the binding.

- An array argument is an array reference, such as `\@coeffs` or `[1, 2]`.
- An interval is `[a, b]`, with finite ends and `a < b`.
- Create output and work arrays with their length before the call. The binding does not size them.
- `hessenberg_eigenvalues` also changes `h`, a flat table in row order.
- A callback `f` is a code reference. It takes one number and returns one number.
- Do not share writable arrays between calls in progress.
- `MAX_LEN` is 4097 and `MAX_ORDER` is 256.
- Each function below has an `f64` form and an `_f32` form with the same arguments.

The examples are pieces of a program. They use `use Math::RiceMath::Cheb qw(...)` with the function name.

| Function | What it does |
|---|---|
| [`chebyshev_points_first`](#chebyshev_points_first), `chebyshev_points_first_f32` | Gives you the places where you should read a function, when you want n points that stay inside the interval. |
| [`chebyshev_points_second`](#chebyshev_points_second), `chebyshev_points_second_f32` | Gives you the places where you should read a function, when you want n points that include both ends of the interval. |
| [`values_to_coeffs`](#values_to_coeffs), `values_to_coeffs_f32` | Turns n readings of a function into the n numbers of its series. |
| [`coeffs_to_values`](#coeffs_to_values), `coeffs_to_values_f32` | Turns the numbers of a series back into readings at the second-kind points. |
| [`values_to_coeffs_u`](#values_to_coeffs_u), `values_to_coeffs_u_f32` | Turns n readings with standard deviations into the numbers of their series, with a standard deviation for each number. |
| [`coeffs_to_values_u`](#coeffs_to_values_u), `coeffs_to_values_u_f32` | Turns the numbers of a series, with standard deviations, back into readings at the second-kind points, with a standard deviation for each reading. |
| [`eval_series_u`](#eval_series_u), `eval_series_u_f32` | Tells you the value of a series, and its standard deviation, at one point on the range -1 to 1. |
| [`amplitude_phase`](#amplitude_phase), `amplitude_phase_f32` | Gives the amplitude and the phase of a complex number whose real and imaginary parts have standard deviations. |
| [`values_first_to_coeffs`](#values_first_to_coeffs), `values_first_to_coeffs_f32` | Turns n readings of a function into the n numbers of its series. |
| [`coeffs_to_values_first`](#coeffs_to_values_first), `coeffs_to_values_first_f32` | Turns the numbers of a series back into readings at the first-kind points. |
| [`eval_series`](#eval_series), `eval_series_f32` | Tells you the value of a series at one point, when the series lives on the range -1 to 1. |
| [`eval_series_on`](#eval_series_on), `eval_series_on_f32` | Tells you the value of a series at one point of your own interval. |
| [`barycentric_weights_second`](#barycentric_weights_second), `barycentric_weights_second_f32` | Gives you the fixed weights for n second-kind points. |
| [`barycentric_weights_first`](#barycentric_weights_first), `barycentric_weights_first_f32` | Gives you the fixed weights for n first-kind points. |
| [`barycentric_eval`](#barycentric_eval), `barycentric_eval_f32` | Tells you the value of a curve between its samples, with no series. |
| [`barycentric_eval_first`](#barycentric_eval_first), `barycentric_eval_first_f32` | Tells you the value of a curve between its samples, with no series. |
| [`barycentric_derivative`](#barycentric_derivative), `barycentric_derivative_f32` | Tells you the slope of a curve at one point, from readings at the second-kind points. |
| [`barycentric_derivative_first`](#barycentric_derivative_first), `barycentric_derivative_first_f32` | Tells you the slope of a curve at one point, from readings at the first-kind points. |
| [`from_fn`](#from_fn), `from_fn_f32` | Builds a series from a function that you can call. |
| [`from_fn_adaptive`](#from_fn_adaptive), `from_fn_adaptive_f32` | Builds a series from a function, and picks the number of terms for you. |
| [`derivative`](#derivative), `derivative_f32` | Gives you the series of the slope of a curve. |
| [`integral`](#integral), `integral_f32` | Gives you the series of the area under a curve, counted from the left end. |
| [`definite_integral`](#definite_integral), `definite_integral_f32` | Tells you the total area under a curve from its left end to its right end. |
| [`derivative_at`](#derivative_at), `derivative_at_f32` | Tells you the slope of a series at one point of your interval. |
| [`derivative_n`](#derivative_n), `derivative_n_f32` | Gives you the series of the m-th slope of a curve. |
| [`integral_between`](#integral_between), `integral_between_f32` | Tells you the area under a curve between two points that you choose. |
| [`clenshaw_curtis_weights`](#clenshaw_curtis_weights), `clenshaw_curtis_weights_f32` | Gives you the weights of an area rule for n second-kind points. |
| [`fejer_weights`](#fejer_weights), `fejer_weights_f32` | Gives you the weights of an area rule for n first-kind points. |
| [`series_add`](#series_add), `series_add_f32` | Adds two series. |
| [`series_multiply`](#series_multiply), `series_multiply_f32` | Multiplies two series. |
| [`series_multiply_x`](#series_multiply_x), `series_multiply_x_f32` | Multiplies a series by the plain variable x. |
| [`series_from_monomial`](#series_from_monomial), `series_from_monomial_f32` | Turns a list of powers of x into a Chebyshev series. |
| [`series_to_monomial`](#series_to_monomial), `series_to_monomial_f32` | Turns a Chebyshev series into a list of powers of x. |
| [`series_quotient`](#series_quotient), `series_quotient_f32` | Divides one series by another. |
| [`series_compose`](#series_compose), `series_compose_f32` | Puts one series inside another. |
| [`hessenberg_eigenvalues`](#hessenberg_eigenvalues), `hessenberg_eigenvalues_f32` | Finds the eigenvalues of a square table of numbers that has zeros below its first lower diagonal. |
| [`roots`](#roots), `roots_f32` | Finds the places where a curve equals zero. |
| [`series_extrema`](#series_extrema), `series_extrema_f32` | Finds the lowest and the highest value of a curve on its interval. |
| [`values_to_coeffs_fast`](#values_to_coeffs_fast), `values_to_coeffs_fast_f32` | Turns n readings of a function into the n numbers of its series, with a fast cosine transform. |
| [`values_first_to_coeffs_fast`](#values_first_to_coeffs_fast), `values_first_to_coeffs_fast_f32` | Turns n readings of a function into the n numbers of its series, with a fast cosine transform. |
| [`coeffs_to_values_fast`](#coeffs_to_values_fast), `coeffs_to_values_fast_f32` | Turns the numbers of a series back into readings at the second-kind points, with a fast cosine transform. |
| [`coeffs_to_values_first_fast`](#coeffs_to_values_first_fast), `coeffs_to_values_first_fast_f32` | Turns the numbers of a series back into readings at the first-kind points, with a fast cosine transform. |
| [`amplitude_phase`](#amplitude_phase), `amplitude_phase_f32` | Turns a real and an imaginary part, each with a standard deviation, into the size and the angle of a complex number. |
| [`fast_work_len`](#fast_work_len) | Gives the work array length for a fast transform. |
| `minimax`, `minimax_f32`, `minimax_weighted`, `minimax_weighted_f32`, `minimax_work_len` | Finds the polynomial of a given degree with the smallest largest error (the Remez method). See [Best polynomial](#best-polynomial-remez-method). |

#### Points

### `chebyshev_points_first`

- **In plain words:** Gives you the places where you should read a function, when you want n points that stay inside the interval. Use it before you sample a function.
- **Call:** `chebyshev_points_first(\@out);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `out` | array reference of numbers | none (unit coordinate) | an empty list to fill. | Its length n is the number of points. Allowed: 1 to 4097. |

- **Result:** nothing (`undef`): the function fills the array that you give it. The points on the unit interval, from -1 up to 1. The ends are not included.
- **Single precision:** `chebyshev_points_first_f32` takes the same arguments. It rounds inputs and callback results to a 32-bit `float`.
- **Errors:** `out` has length 0, or length above 4097.
  - `Math::RiceMath::Cheb::Error::TooLarge`: see the cases above. Correct it: Use at most 4097 numbers (at most 256 for a degree or an order).
- **Example:**

```perl
my @out = (0) x 3;
chebyshev_points_first( \@out );
printf "[%s]\n", join ' ', map { sprintf '%.6f', $_ } @out;
```

```text
[-0.866025 0.000000 0.866025]
```

- **Method:** It uses the cosine formula for the first-kind points.

### `chebyshev_points_second`

- **In plain words:** Gives you the places where you should read a function, when you want n points that include both ends of the interval. Use it before you sample a function.
- **Call:** `chebyshev_points_second(\@out);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `out` | array reference of numbers | none (unit coordinate) | an empty list to fill. | Its length n is the number of points. Allowed: 1 to 4097. |

- **Result:** nothing (`undef`): the function fills the array that you give it. The points on the unit interval, from -1 up to 1. The ends are included.
- **Single precision:** `chebyshev_points_second_f32` takes the same arguments. It rounds inputs and callback results to a 32-bit `float`.
- **Errors:** `out` has length 0, or length above 4097.
  - `Math::RiceMath::Cheb::Error::TooLarge`: see the cases above. Correct it: Use at most 4097 numbers (at most 256 for a degree or an order).
- **Example:**

```perl
my @out = (0) x 3;
chebyshev_points_second( \@out );
printf "[%s]\n", join ' ', map { sprintf '%.6f', $_ } @out;
```

```text
[-1.000000 0.000000 1.000000]
```

- **Method:** It uses the cosine formula for the second-kind points.

#### Values and coefficients

### `values_to_coeffs`

- **In plain words:** Turns n readings of a function into the n numbers of its series. Use it when you have samples and you want a series. The samples must come from the second-kind points.
- **Call:** `values_to_coeffs(\@values, \@coeffs);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | array reference of numbers | units of the curve | readings at the second-kind points, in rising order. | Length 1 to 4097. Each must be finite. |
| `coeffs` | array reference of numbers | units of the curve | an empty list to fill. | It must have the same length as `values`. |

- **Result:** nothing (`undef`): the function fills the array that you give it. The coefficients of the series, in `coeffs`.
- **Single precision:** `values_to_coeffs_f32` takes the same arguments. It rounds inputs and callback results to a 32-bit `float`.
- **Errors:** `values` is empty or longer than 4097, a value is not finite, or `coeffs` has a different length.
  - `Math::RiceMath::Cheb::Error::EmptySlice`: see the cases above. Correct it: Pass at least one number.
  - `Math::RiceMath::Cheb::Error::TooLarge`: see the cases above. Correct it: Use at most 4097 numbers (at most 256 for a degree or an order).
  - `Math::RiceMath::Cheb::Error::InvalidInput`: see the cases above. Correct it: Pass finite numbers, and keep each number inside the range in the Inputs table.
  - `Math::RiceMath::Cheb::Error::LengthMismatch`: see the cases above. Correct it: Give `out` the length that the Inputs table states.
- **Example:**

```perl
my @coeffs = (0) x 3;
values_to_coeffs( [ 1, 2, 4 ], \@coeffs );
printf "[%s]\n", join ' ', map { sprintf '%.6f', $_ } @coeffs;
```

```text
[2.250000 1.500000 0.250000]
```

- **Method:** It applies a cosine transform to the values.

### `coeffs_to_values`

- **In plain words:** Turns the numbers of a series back into readings at the second-kind points. Use it when you have a series and you want samples.
- **Call:** `coeffs_to_values(\@coeffs, \@values);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `coeffs` | array reference of numbers | units of the curve | the series. | Length 1 to 4097. Each must be finite. |
| `values` | array reference of numbers | units of the curve | an empty list to fill. | It must have the same length as `coeffs`. |

- **Result:** nothing (`undef`): the function fills the array that you give it. The values at the second-kind points, in `values`.
- **Single precision:** `coeffs_to_values_f32` takes the same arguments. It rounds inputs and callback results to a 32-bit `float`.
- **Errors:** `coeffs` is empty or longer than 4097, a coefficient is not finite, or `values` has a different length.
  - `Math::RiceMath::Cheb::Error::EmptySlice`: see the cases above. Correct it: Pass at least one number.
  - `Math::RiceMath::Cheb::Error::TooLarge`: see the cases above. Correct it: Use at most 4097 numbers (at most 256 for a degree or an order).
  - `Math::RiceMath::Cheb::Error::InvalidInput`: see the cases above. Correct it: Pass finite numbers, and keep each number inside the range in the Inputs table.
  - `Math::RiceMath::Cheb::Error::LengthMismatch`: see the cases above. Correct it: Give `out` the length that the Inputs table states.
- **Example:**

```perl
my @values = (0) x 3;
coeffs_to_values( [ 2.5, 1.5, 1 ], \@values );
printf "[%s]\n", join ' ', map { sprintf '%.6f', $_ } @values;
```

```text
[2.000000 1.500000 5.000000]
```

- **Method:** It reads the series at each point with the Clenshaw method.

### `values_first_to_coeffs`

- **In plain words:** Turns n readings of a function into the n numbers of its series. Use it when your samples come from the first-kind points.
- **Call:** `values_first_to_coeffs(\@values, \@coeffs);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | array reference of numbers | units of the curve | readings at the first-kind points, in rising order. | Length 1 to 4097. Each must be finite. |
| `coeffs` | array reference of numbers | units of the curve | an empty list to fill. | It must have the same length as `values`. |

- **Result:** nothing (`undef`): the function fills the array that you give it. The coefficients of the series, in `coeffs`.
- **Single precision:** `values_first_to_coeffs_f32` takes the same arguments. It rounds inputs and callback results to a 32-bit `float`.
- **Errors:** `values` is empty or longer than 4097, a value is not finite, or `coeffs` has a different length.
  - `Math::RiceMath::Cheb::Error::EmptySlice`: see the cases above. Correct it: Pass at least one number.
  - `Math::RiceMath::Cheb::Error::TooLarge`: see the cases above. Correct it: Use at most 4097 numbers (at most 256 for a degree or an order).
  - `Math::RiceMath::Cheb::Error::InvalidInput`: see the cases above. Correct it: Pass finite numbers, and keep each number inside the range in the Inputs table.
  - `Math::RiceMath::Cheb::Error::LengthMismatch`: see the cases above. Correct it: Give `out` the length that the Inputs table states.
- **Example:**

```perl
my @coeffs = (0) x 3;
values_first_to_coeffs( [ 1, 2, 4 ], \@coeffs );
printf "[%s]\n", join ' ', map { sprintf '%.6f', $_ } @coeffs;
```

```text
[2.333333 1.732051 0.333333]
```

- **Method:** It applies a cosine transform for the first-kind points.

### `coeffs_to_values_first`

- **In plain words:** Turns the numbers of a series back into readings at the first-kind points. Use it when you want samples at those points.
- **Call:** `coeffs_to_values_first(\@coeffs, \@values);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `coeffs` | array reference of numbers | units of the curve | the series. | Length 1 to 4097. Each must be finite. |
| `values` | array reference of numbers | units of the curve | an empty list to fill. | It must have the same length as `coeffs`. |

- **Result:** nothing (`undef`): the function fills the array that you give it. The values at the first-kind points, in `values`.
- **Single precision:** `coeffs_to_values_first_f32` takes the same arguments. It rounds inputs and callback results to a 32-bit `float`.
- **Errors:** `coeffs` is empty or longer than 4097, a coefficient is not finite, or `values` has a different length.
  - `Math::RiceMath::Cheb::Error::EmptySlice`: see the cases above. Correct it: Pass at least one number.
  - `Math::RiceMath::Cheb::Error::TooLarge`: see the cases above. Correct it: Use at most 4097 numbers (at most 256 for a degree or an order).
  - `Math::RiceMath::Cheb::Error::InvalidInput`: see the cases above. Correct it: Pass finite numbers, and keep each number inside the range in the Inputs table.
  - `Math::RiceMath::Cheb::Error::LengthMismatch`: see the cases above. Correct it: Give `out` the length that the Inputs table states.
- **Example:**

```perl
my @values = (0) x 3;
coeffs_to_values_first( [ 2.5, 1.5, 1 ], \@values );
printf "[%s]\n", join ' ', map { sprintf '%.6f', $_ } @values;
```

```text
[1.700962 1.500000 4.299038]
```

- **Method:** It reads the series at each point with the Clenshaw method.

#### Reading a series

### `eval_series`

- **In plain words:** Tells you the value of a series at one point, when the series lives on the range -1 to 1.
- **Call:** `my $value = eval_series(\@coeffs, $x);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `coeffs` | array reference of numbers | units of the curve | the series. | Length 1 to 4097. Each must be finite. |
| `x` | number | none (unit coordinate) | the point. | It must be finite. The result is accurate for -1 to 1. |

- **Result:** a number. The value of the series at `x`.
- **Single precision:** `eval_series_f32` takes the same arguments. It rounds inputs and callback results to a 32-bit `float`.
- **Errors:** `coeffs` is empty or longer than 4097, a coefficient is not finite, or `x` is not finite.
  - `Math::RiceMath::Cheb::Error::EmptySlice`: see the cases above. Correct it: Pass at least one number.
  - `Math::RiceMath::Cheb::Error::TooLarge`: see the cases above. Correct it: Use at most 4097 numbers (at most 256 for a degree or an order).
  - `Math::RiceMath::Cheb::Error::InvalidInput`: see the cases above. Correct it: Pass finite numbers, and keep each number inside the range in the Inputs table.
- **Example:**

```perl
my $v = eval_series( [ 1.5, 2, 0.5 ], 0.5 );
printf "%.6f\n", $v;
```

```text
2.250000
```

- **Method:** It uses the Clenshaw method.

### `values_to_coeffs_u`

- **In plain words:** Turns n readings with standard deviations into the numbers of their series, with a standard deviation for each number.
- **Call:** `my @c = (0) x 3; my @s = (0) x 3; values_to_coeffs_u(\@values, \@std_dev, \@c, \@s);`
- **Inputs:** see the list below; each array is an array reference of finite numbers, length 1 to 4097. A standard deviation is finite and not negative.
- **Single precision:** `values_to_coeffs_u_f32` takes the same arguments with 32-bit `float` numbers.
- **Errors:** an input is empty, too long or not finite, a standard deviation is not valid, or an output has a different length.
  - `Math::RiceMath::Cheb::Error::InvalidInput`: see the cases above. Correct it: Pass finite numbers, and keep each number inside its range.
- **Example:**

```perl
my @c = (0) x 3;
my @s = (0) x 3;
values_to_coeffs_u( [ 1, 2, 4 ], [0], \@c, \@s );
print "@s\n";
```

```text
0 0 0
```

### `coeffs_to_values_u`

- **In plain words:** Turns the numbers of a series, with standard deviations, back into readings at the second-kind points, with a standard deviation for each reading.
- **Call:** `my @v = (0) x 3; my @s = (0) x 3; coeffs_to_values_u(\@coeffs, \@std_dev, \@v, \@s);`
- **Inputs:** see the list below; each array is an array reference of finite numbers, length 1 to 4097. A standard deviation is finite and not negative.
- **Single precision:** `coeffs_to_values_u_f32` takes the same arguments with 32-bit `float` numbers.
- **Errors:** an input is empty, too long or not finite, a standard deviation is not valid, or an output has a different length.
  - `Math::RiceMath::Cheb::Error::InvalidInput`: see the cases above. Correct it: Pass finite numbers, and keep each number inside its range.
- **Example:**

```perl
my @v = (0) x 3;
my @s = (0) x 3;
coeffs_to_values_u( [ 2.5, 1.5, 1 ], [0], \@v, \@s );
print "@s\n";
```

```text
0 0 0
```

### `eval_series_u`

- **In plain words:** Tells you the value of a series, and its standard deviation, at one point on the range -1 to 1.
- **Call:** `my ($value, $std) = eval_series_u(\@coeffs, \@std_dev, $x);`
- **Inputs:** see the list below; each array is an array reference of finite numbers, length 1 to 4097. A standard deviation is finite and not negative.
- **Single precision:** `eval_series_u_f32` takes the same arguments with 32-bit `float` numbers.
- **Errors:** an input is empty, too long or not finite, a standard deviation is not valid, or an output has a different length.
  - `Math::RiceMath::Cheb::Error::InvalidInput`: see the cases above. Correct it: Pass finite numbers, and keep each number inside its range.
- **Example:**

```perl
my ( $v, $s ) = eval_series_u( [ 1, 2 ], [0], 0 );
print "$v $s\n";
```

```text
1 0
```

### `amplitude_phase`

- **In plain words:** Gives the amplitude and the phase of a complex number whose real and imaginary parts have standard deviations.
- **Call:** `my @out = (0) x 4; amplitude_phase($re, $re_std, $im, $im_std, \@out);`
- **Inputs:** see the list below; each array is an array reference of finite numbers, length 1 to 4097. A standard deviation is finite and not negative.
- **Single precision:** `amplitude_phase_f32` takes the same arguments with 32-bit `float` numbers.
- **Errors:** an input is empty, too long or not finite, a standard deviation is not valid, or an output has a different length.
  - `Math::RiceMath::Cheb::Error::InvalidInput`: see the cases above. Correct it: Pass finite numbers, and keep each number inside its range.
- **Example:**

```perl
my @out = (0) x 4;
amplitude_phase( 3, 0, 4, 0, \@out );
print "$out[0]\n";
```

```text
5
```

### `eval_series_on`

- **In plain words:** Tells you the value of a series at one point of your own interval. Use it when your function does not live on -1 to 1.
- **Call:** `my $value = eval_series_on($interval, \@coeffs, $t);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `interval` | array reference `[a, b]` | units of the interval | the range of the series. | none |
| `coeffs` | array reference of numbers | units of the curve | the series. | Length 1 to 4097. Each must be finite. |
| `t` | number | units of the interval | the point, in the units of the interval. | It must be finite. The result is accurate from `a` to `b`. |

- **Result:** a number. The value of the series at `t`.
- **Single precision:** `eval_series_on_f32` takes the same arguments. It rounds inputs and callback results to a 32-bit `float`.
- **Errors:** `coeffs` is empty or longer than 4097, a coefficient is not finite, or `t` is not finite.
  - `Math::RiceMath::Cheb::Error::EmptySlice`: see the cases above. Correct it: Pass at least one number.
  - `Math::RiceMath::Cheb::Error::TooLarge`: see the cases above. Correct it: Use at most 4097 numbers (at most 256 for a degree or an order).
  - `Math::RiceMath::Cheb::Error::InvalidInput`: see the cases above. Correct it: Pass finite numbers, and keep each number inside the range in the Inputs table.
- **Example:**

```perl
my $v = eval_series_on( [ 0, 2 ], [ 1.5, 2, 0.5 ], 1.5 );
printf "%.6f\n", $v;
```

```text
2.250000
```

- **Method:** It moves `t` to the unit interval, then uses the Clenshaw method.

#### Reading values between points

### `barycentric_weights_second`

- **In plain words:** Gives you the fixed weights for n second-kind points. Use them to read a curve between its samples.
- **Call:** `barycentric_weights_second(\@out);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `out` | array reference of numbers | none (weights have no unit) | an empty list to fill. | Its length n is the number of points. Allowed: 1 to 4097. |

- **Result:** nothing (`undef`): the function fills the array that you give it. n weights, one for each point.
- **Single precision:** `barycentric_weights_second_f32` takes the same arguments. It rounds inputs and callback results to a 32-bit `float`.
- **Errors:** `out` has length 0, or length above 4097.
  - `Math::RiceMath::Cheb::Error::TooLarge`: see the cases above. Correct it: Use at most 4097 numbers (at most 256 for a degree or an order).
- **Example:**

```perl
my @out = (0) x 3;
barycentric_weights_second( \@out );
printf "[%s]\n", join ' ', map { sprintf '%.6f', $_ } @out;
```

```text
[0.500000 -1.000000 0.500000]
```

- **Method:** It uses the closed formula for the weights, which alternate in sign.

### `barycentric_weights_first`

- **In plain words:** Gives you the fixed weights for n first-kind points. Use them to read a curve between its samples.
- **Call:** `barycentric_weights_first(\@out);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `out` | array reference of numbers | none (weights have no unit) | an empty list to fill. | Its length n is the number of points. Allowed: 1 to 4097. |

- **Result:** nothing (`undef`): the function fills the array that you give it. n weights, one for each point.
- **Single precision:** `barycentric_weights_first_f32` takes the same arguments. It rounds inputs and callback results to a 32-bit `float`.
- **Errors:** `out` has length 0, or length above 4097.
  - `Math::RiceMath::Cheb::Error::TooLarge`: see the cases above. Correct it: Use at most 4097 numbers (at most 256 for a degree or an order).
- **Example:**

```perl
my @out = (0) x 3;
barycentric_weights_first( \@out );
printf "[%s]\n", join ' ', map { sprintf '%.6f', $_ } @out;
```

```text
[0.500000 -1.000000 0.500000]
```

- **Method:** It uses the closed formula for the first-kind weights.

### `barycentric_eval`

- **In plain words:** Tells you the value of a curve between its samples, with no series. Use it when you only have readings at the second-kind points.
- **Call:** `my $value = barycentric_eval(\@values, $x);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | array reference of numbers | units of the curve | readings at the second-kind points, in rising order. | Length 1 to 4097. Each must be finite. |
| `x` | number | none (unit coordinate) | the point to read. | It must be finite. The result is accurate for -1 to 1. |

- **Result:** a number. The value at `x`. If `x` is one of the points, you get that exact reading.
- **Single precision:** `barycentric_eval_f32` takes the same arguments. It rounds inputs and callback results to a 32-bit `float`.
- **Errors:** `values` is empty or longer than 4097, a value is not finite, or `x` is not finite.
  - `Math::RiceMath::Cheb::Error::EmptySlice`: see the cases above. Correct it: Pass at least one number.
  - `Math::RiceMath::Cheb::Error::TooLarge`: see the cases above. Correct it: Use at most 4097 numbers (at most 256 for a degree or an order).
  - `Math::RiceMath::Cheb::Error::InvalidInput`: see the cases above. Correct it: Pass finite numbers, and keep each number inside the range in the Inputs table.
- **Example:**

```perl
my $v = barycentric_eval( [ 1, 2, 4 ], 0.5 );
printf "%.6f\n", $v;
```

```text
2.875000
```

- **Method:** It uses the barycentric formula with the second-kind weights.

### `barycentric_eval_first`

- **In plain words:** Tells you the value of a curve between its samples, with no series. Use it when you only have readings at the first-kind points.
- **Call:** `my $value = barycentric_eval_first(\@values, $x);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | array reference of numbers | units of the curve | readings at the first-kind points, in rising order. | Length 1 to 4097. Each must be finite. |
| `x` | number | none (unit coordinate) | the point to read. | It must be finite. The result is accurate for -1 to 1. |

- **Result:** a number. The value at `x`. If `x` is one of the points, you get that exact reading.
- **Single precision:** `barycentric_eval_first_f32` takes the same arguments. It rounds inputs and callback results to a 32-bit `float`.
- **Errors:** `values` is empty or longer than 4097, a value is not finite, or `x` is not finite.
  - `Math::RiceMath::Cheb::Error::EmptySlice`: see the cases above. Correct it: Pass at least one number.
  - `Math::RiceMath::Cheb::Error::TooLarge`: see the cases above. Correct it: Use at most 4097 numbers (at most 256 for a degree or an order).
  - `Math::RiceMath::Cheb::Error::InvalidInput`: see the cases above. Correct it: Pass finite numbers, and keep each number inside the range in the Inputs table.
- **Example:**

```perl
my $v = barycentric_eval_first( [ 1, 2, 4 ], 0.5 );
printf "%.6f\n", $v;
```

```text
3.032692
```

- **Method:** It uses the barycentric formula with the first-kind weights.

### `barycentric_derivative`

- **In plain words:** Tells you the slope of a curve at one point, from readings at the second-kind points. Use it when you have samples and you want the slope, with no series.
- **Call:** `my $value = barycentric_derivative(\@values, $x);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | array reference of numbers | units of the curve | readings at the second-kind points, in rising order. | Length 1 to 4097. Each must be finite. |
| `x` | number | none (unit coordinate) | the point to read, on the unit interval. | It must be finite. |

- **Result:** a number. The slope at `x`, for each unit step of the unit coordinate.
- **Single precision:** `barycentric_derivative_f32` takes the same arguments. It rounds inputs and callback results to a 32-bit `float`.
- **Errors:** `values` is empty or longer than 4097, a value is not finite, or `x` is not finite.
  - `Math::RiceMath::Cheb::Error::EmptySlice`: see the cases above. Correct it: Pass at least one number.
  - `Math::RiceMath::Cheb::Error::TooLarge`: see the cases above. Correct it: Use at most 4097 numbers (at most 256 for a degree or an order).
  - `Math::RiceMath::Cheb::Error::InvalidInput`: see the cases above. Correct it: Pass finite numbers, and keep each number inside the range in the Inputs table.
- **Example:**

```perl
my $v = barycentric_derivative( [ 1, 2, 4 ], 0.5 );
printf "%.6f\n", $v;
```

```text
2.000000
```

- **Method:** It differentiates the barycentric formula with the second-kind weights.

### `barycentric_derivative_first`

- **In plain words:** Tells you the slope of a curve at one point, from readings at the first-kind points. Use it when you have samples and you want the slope, with no series.
- **Call:** `my $value = barycentric_derivative_first(\@values, $x);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | array reference of numbers | units of the curve | readings at the first-kind points, in rising order. | Length 1 to 4097. Each must be finite. |
| `x` | number | none (unit coordinate) | the point to read, on the unit interval. | It must be finite. |

- **Result:** a number. The slope at `x`, for each unit step of the unit coordinate.
- **Single precision:** `barycentric_derivative_first_f32` takes the same arguments. It rounds inputs and callback results to a 32-bit `float`.
- **Errors:** `values` is empty or longer than 4097, a value is not finite, or `x` is not finite.
  - `Math::RiceMath::Cheb::Error::EmptySlice`: see the cases above. Correct it: Pass at least one number.
  - `Math::RiceMath::Cheb::Error::TooLarge`: see the cases above. Correct it: Use at most 4097 numbers (at most 256 for a degree or an order).
  - `Math::RiceMath::Cheb::Error::InvalidInput`: see the cases above. Correct it: Pass finite numbers, and keep each number inside the range in the Inputs table.
- **Example:**

```perl
my $v = barycentric_derivative_first( [ 1, 2, 4 ], 0.5 );
printf "%.6f\n", $v;
```

```text
2.398717
```

- **Method:** It differentiates the barycentric formula with the first-kind weights.

#### Building a series from a function

### `from_fn`

- **In plain words:** Builds a series from a function that you can call. Use it when you know how many terms you want.
- **Call:** `from_fn($f, $interval, \@coeffs, \@work);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | code reference | returns units of the curve | your function. | It must return a finite number at each point of the interval. |
| `interval` | array reference `[a, b]` | units of the interval | the range to cover. | none |
| `coeffs` | array reference of numbers | units of the curve | an empty list to fill. | Its length n is the number of terms. Allowed: 1 to 4097. |
| `work` | array reference of numbers | none (spare space) | a work slice with length at least n. | none |

- **Result:** nothing (`undef`): the function fills the array that you give it. The n coefficients of the series, in `coeffs`.
- **Single precision:** `from_fn_f32` takes the same arguments. It rounds inputs and callback results to a 32-bit `float`.
- **Errors:** `coeffs` is empty or longer than 4097, `work` is shorter than n, or `f` returns a number that is not finite.
  - `Math::RiceMath::Cheb::Error::EmptySlice`: see the cases above. Correct it: Pass at least one number.
  - `Math::RiceMath::Cheb::Error::TooLarge`: see the cases above. Correct it: Use at most 4097 numbers (at most 256 for a degree or an order).
  - `Math::RiceMath::Cheb::Error::InvalidInput`: see the cases above. Correct it: Pass finite numbers, and keep each number inside the range in the Inputs table.
  - `Math::RiceMath::Cheb::Error::SliceTooShort`: see the cases above. Correct it: Give the work slice or output at least the length that the Inputs table states.
- **Example:**

```perl
my @coeffs = (0) x 3;
my @work   = (0) x 3;
from_fn( sub { return $_[0] * $_[0] }, [ 0, 2 ], \@coeffs, \@work );
printf "[%s]\n", join ' ', map { sprintf '%.6f', $_ } @coeffs;
```

```text
[1.500000 2.000000 0.500000]
```

- **Method:** It reads `f` at the second-kind points, then converts the readings to coefficients.

### `from_fn_adaptive`

- **In plain words:** Builds a series from a function, and picks the number of terms for you. Use it when you do not know how many terms the function needs.
- **Call:** `my $count = from_fn_adaptive($f, $interval, $tol, \@coeffs, \@work);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | code reference | returns units of the curve | your function. | It must return a finite number at each point of the interval. |
| `interval` | array reference `[a, b]` | units of the interval | the range to cover. | none |
| `tol` | number | none (a ratio) | the error that you accept, a number above 0 and below 1. | none |
| `coeffs` | array reference of numbers | units of the curve | an empty list to fill. | Its length must be at least 33. |
| `work` | array reference of numbers | none (spare space) | a work slice. | It must hold the largest size that fits in `coeffs`. The sizes are 17, 33, 65, and so on, up to 4097. |

- **Result:** an integer. The number of terms that it kept. The coefficients are in the start of `coeffs`.
- **Single precision:** `from_fn_adaptive_f32` takes the same arguments. It rounds inputs and callback results to a 32-bit `float`.
- **Errors:** `tol` is not finite or not between 0 and 1, `coeffs` or `work` is too short, `f` returns a number that is not finite, or no size is enough for the tolerance.
  - `Math::RiceMath::Cheb::Error::InvalidInput`: see the cases above. Correct it: Pass finite numbers, and keep each number inside the range in the Inputs table.
  - `Math::RiceMath::Cheb::Error::SliceTooShort`: see the cases above. Correct it: Give the work slice or output at least the length that the Inputs table states.
  - `Math::RiceMath::Cheb::Error::NoConvergence`: see the cases above. Correct it: Use a larger tolerance, or check that the input is a smooth curve.
- **Example:**

```perl
my @coeffs = (0) x 33;
my @work   = (0) x 33;
my $n = from_fn_adaptive( sub { return $_[0] * $_[0] }, [ 0, 2 ], 1e-9, \@coeffs, \@work );
printf "%d [%s]\n", $n, join ' ', map { sprintf '%.6f', $_ } @coeffs[ 0 .. $n - 1 ];
```

```text
3 [1.500000 2.000000 0.500000]
```

- **Method:** It doubles the number of points until the last coefficients are small, then cuts the tail.

#### Slope and area

### `derivative`

- **In plain words:** Gives you the series of the slope of a curve. Use it when you want to know how fast the curve changes.
- **Call:** `derivative($interval, \@coeffs, \@out);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `interval` | array reference `[a, b]` | units of the interval | the range of the series. | none |
| `coeffs` | array reference of numbers | units of the curve | the series. | Length 1 to 4097. Each must be finite. |
| `out` | array reference of numbers | see Result | an empty list to fill. | It must have the same length as `coeffs`. |

- **Result:** nothing (`undef`): the function fills the array that you give it. The coefficients of the slope series, in `out`. The last one is zero.
- **Single precision:** `derivative_f32` takes the same arguments. It rounds inputs and callback results to a 32-bit `float`.
- **Errors:** `coeffs` is empty or longer than 4097, a coefficient is not finite, or `out` has a different length.
  - `Math::RiceMath::Cheb::Error::EmptySlice`: see the cases above. Correct it: Pass at least one number.
  - `Math::RiceMath::Cheb::Error::TooLarge`: see the cases above. Correct it: Use at most 4097 numbers (at most 256 for a degree or an order).
  - `Math::RiceMath::Cheb::Error::InvalidInput`: see the cases above. Correct it: Pass finite numbers, and keep each number inside the range in the Inputs table.
  - `Math::RiceMath::Cheb::Error::LengthMismatch`: see the cases above. Correct it: Give `out` the length that the Inputs table states.
- **Example:**

```perl
my @out = (0) x 3;
derivative( [ 0, 2 ], [ 1.5, 2, 0.5 ], \@out );
printf "[%s]\n", join ' ', map { sprintf '%.6f', $_ } @out;
```

```text
[2.000000 2.000000 0.000000]
```

- **Method:** It uses the recurrence for the coefficients of a derivative, then scales by the half width.

### `integral`

- **In plain words:** Gives you the series of the area under a curve, counted from the left end. Use it when you want a running total.
- **Call:** `integral($interval, \@coeffs, \@out);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `interval` | array reference `[a, b]` | units of the interval | the range of the series. | none |
| `coeffs` | array reference of numbers | units of the curve | the series. | Length 1 to 4097. Each must be finite. |
| `out` | array reference of numbers | see Result | an empty list to fill. | Its length must be one more than the length of `coeffs`. |

- **Result:** nothing (`undef`): the function fills the array that you give it. The coefficients of the area series, in `out`. The area at the left end is zero.
- **Single precision:** `integral_f32` takes the same arguments. It rounds inputs and callback results to a 32-bit `float`.
- **Errors:** `coeffs` is empty or longer than 4097, a coefficient is not finite, or `out` has the wrong length.
  - `Math::RiceMath::Cheb::Error::EmptySlice`: see the cases above. Correct it: Pass at least one number.
  - `Math::RiceMath::Cheb::Error::TooLarge`: see the cases above. Correct it: Use at most 4097 numbers (at most 256 for a degree or an order).
  - `Math::RiceMath::Cheb::Error::InvalidInput`: see the cases above. Correct it: Pass finite numbers, and keep each number inside the range in the Inputs table.
  - `Math::RiceMath::Cheb::Error::LengthMismatch`: see the cases above. Correct it: Give `out` the length that the Inputs table states.
- **Example:**

```perl
my @out = (0) x 4;
integral( [ 0, 2 ], [ 1.5, 2, 0.5 ], \@out );
printf "[%s]\n", join ' ', map { sprintf '%.6f', $_ } @out;
```

```text
[0.833333 1.250000 0.500000 0.083333]
```

- **Method:** It uses the recurrence for the coefficients of an integral, then scales by the half width.

### `definite_integral`

- **In plain words:** Tells you the total area under a curve from its left end to its right end. Use it when you want one number, not a series.
- **Call:** `my $value = definite_integral($interval, \@coeffs);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `interval` | array reference `[a, b]` | units of the interval | the range of the series. | none |
| `coeffs` | array reference of numbers | units of the curve | the series. | Length 1 to 4097. Each must be finite. |

- **Result:** a number. The area, in the units of the curve times the units of the interval.
- **Single precision:** `definite_integral_f32` takes the same arguments. It rounds inputs and callback results to a 32-bit `float`.
- **Errors:** `coeffs` is empty or longer than 4097, or a coefficient is not finite.
  - `Math::RiceMath::Cheb::Error::EmptySlice`: see the cases above. Correct it: Pass at least one number.
  - `Math::RiceMath::Cheb::Error::TooLarge`: see the cases above. Correct it: Use at most 4097 numbers (at most 256 for a degree or an order).
  - `Math::RiceMath::Cheb::Error::InvalidInput`: see the cases above. Correct it: Pass finite numbers, and keep each number inside the range in the Inputs table.
- **Example:**

```perl
my $area = definite_integral( [ 0, 2 ], [ 1.5, 2, 0.5 ] );
printf "%.6f\n", $area;
```

```text
2.666667
```

- **Method:** It adds the known area of each even term and scales by the half width.

### `derivative_at`

- **In plain words:** Tells you the slope of a series at one point of your interval. Use it when you want one slope, not a series.
- **Call:** `my $value = derivative_at($interval, \@coeffs, $t);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `interval` | array reference `[a, b]` | units of the interval | the range of the series. | none |
| `coeffs` | array reference of numbers | units of the curve | the series. | Length 1 to 4097. Each must be finite. |
| `t` | number | units of the interval | the point, in the units of the interval. | It must be finite. |

- **Result:** a number. The slope at `t`, in the units of the curve per unit of the interval.
- **Single precision:** `derivative_at_f32` takes the same arguments. It rounds inputs and callback results to a 32-bit `float`.
- **Errors:** `coeffs` is empty or longer than 4097, a coefficient is not finite, or `t` is not finite.
  - `Math::RiceMath::Cheb::Error::EmptySlice`: see the cases above. Correct it: Pass at least one number.
  - `Math::RiceMath::Cheb::Error::TooLarge`: see the cases above. Correct it: Use at most 4097 numbers (at most 256 for a degree or an order).
  - `Math::RiceMath::Cheb::Error::InvalidInput`: see the cases above. Correct it: Pass finite numbers, and keep each number inside the range in the Inputs table.
- **Example:**

```perl
my $slope = derivative_at( [ 0, 2 ], [ 1.5, 2, 0.5 ], 1.5 );
printf "%.6f\n", $slope;
```

```text
3.000000
```

- **Method:** It runs a Clenshaw-type recurrence on the derivative series, then divides by the half width.

### `derivative_n`

- **In plain words:** Gives you the series of the m-th slope of a curve. Use it when you want the slope of the slope, or higher.
- **Call:** `derivative_n($interval, \@coeffs, $m, \@out);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `interval` | array reference `[a, b]` | units of the interval | the range of the series. | none |
| `coeffs` | array reference of numbers | units of the curve | the series. | Length 1 to 4097. Each must be finite. |
| `m` | integer | count | how many times to take the slope. | It must not be negative. |
| `out` | array reference of numbers | see Result | an empty list to fill. | It must have the same length as `coeffs`. |

- **Result:** nothing (`undef`): the function fills the array that you give it. The coefficients of the m-th slope series, in `out`. If `m` is not below the length of `coeffs`, all of them are zero.
- **Single precision:** `derivative_n_f32` takes the same arguments. It rounds inputs and callback results to a 32-bit `float`.
- **Errors:** `coeffs` is empty or longer than 4097, a coefficient is not finite, `m` is negative, or `out` has a different length.
  - `Math::RiceMath::Cheb::Error::EmptySlice`: see the cases above. Correct it: Pass at least one number.
  - `Math::RiceMath::Cheb::Error::TooLarge`: see the cases above. Correct it: Use at most 4097 numbers (at most 256 for a degree or an order).
  - `Math::RiceMath::Cheb::Error::InvalidInput`: see the cases above. Correct it: Pass finite numbers, and keep each number inside the range in the Inputs table.
  - `Math::RiceMath::Cheb::Error::LengthMismatch`: see the cases above. Correct it: Give `out` the length that the Inputs table states.
- **Example:**

```perl
my @out = (0) x 3;
derivative_n( [ 0, 2 ], [ 1.5, 2, 0.5 ], 2, \@out );
printf "[%s]\n", join ' ', map { sprintf '%.6f', $_ } @out;
```

```text
[2.000000 0.000000 0.000000]
```

- **Method:** It applies the recurrence for the coefficients of a derivative m times, then scales by the half width.

### `integral_between`

- **In plain words:** Tells you the area under a curve between two points that you choose. Use it when you want the area of a part of the interval.
- **Call:** `my $value = integral_between($interval, \@coeffs, $u, $v);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `interval` | array reference `[a, b]` | units of the interval | the range of the series. | none |
| `coeffs` | array reference of numbers | units of the curve | the series. | Length 1 to 4097. Each must be finite. |
| `u` | number | units of the interval | the start point, in the units of the interval. | It must be finite. |
| `v` | number | units of the interval | the end point, in the same units. | It must be finite. |

- **Result:** a number. The area from `u` to `v`, in the units of the curve times the units of the interval. It is negative when `v` is below `u`.
- **Single precision:** `integral_between_f32` takes the same arguments. It rounds inputs and callback results to a 32-bit `float`.
- **Errors:** `coeffs` is empty or longer than 4097, a coefficient is not finite, or `u` or `v` is not finite.
  - `Math::RiceMath::Cheb::Error::EmptySlice`: see the cases above. Correct it: Pass at least one number.
  - `Math::RiceMath::Cheb::Error::TooLarge`: see the cases above. Correct it: Use at most 4097 numbers (at most 256 for a degree or an order).
  - `Math::RiceMath::Cheb::Error::InvalidInput`: see the cases above. Correct it: Pass finite numbers, and keep each number inside the range in the Inputs table.
- **Example:**

```perl
my $area = integral_between( [ 0, 2 ], [ 1.5, 2, 0.5 ], 0, 1 );
printf "%.6f\n", $area;
```

```text
0.333333
```

- **Method:** It reads the area series at `v` and at `u` with a Clenshaw-type recurrence, subtracts, and scales by the half width.

### `clenshaw_curtis_weights`

- **In plain words:** Gives you the weights of an area rule for n second-kind points. Multiply each weight by the reading at its point and add them up to get the area on the range -1 to 1.
- **Call:** `clenshaw_curtis_weights(\@out);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `out` | array reference of numbers | none (weights have no unit) | an empty list to fill. | Its length n is the number of points. Allowed: 1 to 4097. |

- **Result:** nothing (`undef`): the function fills the array that you give it. n weights, one for each second-kind point. They have no unit.
- **Single precision:** `clenshaw_curtis_weights_f32` takes the same arguments. It rounds inputs and callback results to a 32-bit `float`.
- **Errors:** `out` has length 0, or length above 4097.
  - `Math::RiceMath::Cheb::Error::TooLarge`: see the cases above. Correct it: Use at most 4097 numbers (at most 256 for a degree or an order).
- **Example:**

```perl
my @out = (0) x 3;
clenshaw_curtis_weights( \@out );
printf "[%s]\n", join ' ', map { sprintf '%.6f', $_ } @out;
```

```text
[0.333333 1.333333 0.333333]
```

- **Method:** It uses the Clenshaw-Curtis formula.

### `fejer_weights`

- **In plain words:** Gives you the weights of an area rule for n first-kind points. Multiply each weight by the reading at its point and add them up to get the area on the range -1 to 1.
- **Call:** `fejer_weights(\@out);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `out` | array reference of numbers | none (weights have no unit) | an empty list to fill. | Its length n is the number of points. Allowed: 1 to 4097. |

- **Result:** nothing (`undef`): the function fills the array that you give it. n weights, one for each first-kind point. They have no unit.
- **Single precision:** `fejer_weights_f32` takes the same arguments. It rounds inputs and callback results to a 32-bit `float`.
- **Errors:** `out` has length 0, or length above 4097.
  - `Math::RiceMath::Cheb::Error::TooLarge`: see the cases above. Correct it: Use at most 4097 numbers (at most 256 for a degree or an order).
- **Example:**

```perl
my @out = (0) x 3;
fejer_weights( \@out );
printf "[%s]\n", join ' ', map { sprintf '%.6f', $_ } @out;
```

```text
[0.444444 1.111111 0.444444]
```

- **Method:** It uses the first rule of Fejer.

#### Adding and multiplying series

### `series_add`

- **In plain words:** Adds two series. Use it when you add two curves that live on the same interval.
- **Call:** `series_add(\@a, \@b, \@out);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | array reference of numbers | units of the curve | the first series. | Length 1 to 4097. Each must be finite. |
| `b` | array reference of numbers | units of the curve | the second series, with the same rules. | The lengths may differ. |
| `out` | array reference of numbers | see Result | an empty list to fill. | Its length must equal the longer of the two. |

- **Result:** nothing (`undef`): the function fills the array that you give it. The sum series, in `out`.
- **Single precision:** `series_add_f32` takes the same arguments. It rounds inputs and callback results to a 32-bit `float`.
- **Errors:** `a` or `b` is empty, longer than 4097, or holds a number that is not finite, or `out` has the wrong length.
  - `Math::RiceMath::Cheb::Error::EmptySlice`: see the cases above. Correct it: Pass at least one number.
  - `Math::RiceMath::Cheb::Error::TooLarge`: see the cases above. Correct it: Use at most 4097 numbers (at most 256 for a degree or an order).
  - `Math::RiceMath::Cheb::Error::InvalidInput`: see the cases above. Correct it: Pass finite numbers, and keep each number inside the range in the Inputs table.
  - `Math::RiceMath::Cheb::Error::LengthMismatch`: see the cases above. Correct it: Give `out` the length that the Inputs table states.
- **Example:**

```perl
my @out = (0) x 3;
series_add( [ 1, 2 ], [ 0.5, 0.5, 0.25 ], \@out );
printf "[%s]\n", join ' ', map { sprintf '%.6f', $_ } @out;
```

```text
[1.500000 2.500000 0.250000]
```

- **Method:** It adds the coefficients one by one. A missing coefficient counts as zero.

### `series_multiply`

- **In plain words:** Multiplies two series. Use it when you multiply two curves that live on the same interval.
- **Call:** `series_multiply(\@a, \@b, \@out);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | array reference of numbers | units of the curve | the first series. | Length 1 to 4097. Each must be finite. |
| `b` | array reference of numbers | units of the curve | the second series, with the same rules. | none |
| `out` | array reference of numbers | see Result | an empty list to fill. | Its length is 1 to 4097. It must be long enough for the product, or the end of the product is lost. |

- **Result:** nothing (`undef`): the function fills the array that you give it. The product series, in `out`. Terms that do not fit in `out` are dropped.
- **Single precision:** `series_multiply_f32` takes the same arguments. It rounds inputs and callback results to a 32-bit `float`.
- **Errors:** `a` or `b` is empty, longer than 4097, or holds a number that is not finite, or `out` has length 0 or above 4097.
  - `Math::RiceMath::Cheb::Error::EmptySlice`: see the cases above. Correct it: Pass at least one number.
  - `Math::RiceMath::Cheb::Error::TooLarge`: see the cases above. Correct it: Use at most 4097 numbers (at most 256 for a degree or an order).
  - `Math::RiceMath::Cheb::Error::InvalidInput`: see the cases above. Correct it: Pass finite numbers, and keep each number inside the range in the Inputs table.
- **Example:**

```perl
my @out = (0) x 3;
series_multiply( [ 1, 1 ], [ 1, 1 ], \@out );
printf "[%s]\n", join ' ', map { sprintf '%.6f', $_ } @out;
```

```text
[1.500000 2.000000 0.500000]
```

- **Method:** It uses the rule that the product of two Chebyshev terms is half the sum of two terms.

### `series_multiply_x`

- **In plain words:** Multiplies a series by the plain variable x. Use it to build a curve step by step.
- **Call:** `series_multiply_x(\@coeffs, \@out);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `coeffs` | array reference of numbers | units of the curve | the series. | Length 1 to 4097. Each must be finite. |
| `out` | array reference of numbers | see Result | an empty list to fill. | Its length must be one more than the length of `coeffs`. |

- **Result:** nothing (`undef`): the function fills the array that you give it. The coefficients of x times the series, in `out`.
- **Single precision:** `series_multiply_x_f32` takes the same arguments. It rounds inputs and callback results to a 32-bit `float`.
- **Errors:** `coeffs` is empty or longer than 4097, a coefficient is not finite, or `out` has the wrong length.
  - `Math::RiceMath::Cheb::Error::EmptySlice`: see the cases above. Correct it: Pass at least one number.
  - `Math::RiceMath::Cheb::Error::TooLarge`: see the cases above. Correct it: Use at most 4097 numbers (at most 256 for a degree or an order).
  - `Math::RiceMath::Cheb::Error::InvalidInput`: see the cases above. Correct it: Pass finite numbers, and keep each number inside the range in the Inputs table.
  - `Math::RiceMath::Cheb::Error::LengthMismatch`: see the cases above. Correct it: Give `out` the length that the Inputs table states.
- **Example:**

```perl
my @out = (0) x 3;
series_multiply_x( [ 1, 2 ], \@out );
printf "[%s]\n", join ' ', map { sprintf '%.6f', $_ } @out;
```

```text
[1.000000 1.000000 1.000000]
```

- **Method:** It uses the rule that x times a Chebyshev term is half the sum of the two next terms.

#### Changing the basis

### `series_from_monomial`

- **In plain words:** Turns a list of powers of x into a Chebyshev series. Use it when your curve comes as a plain polynomial.
- **Call:** `series_from_monomial(\@a, \@out);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | array reference of numbers | units of the curve | the coefficients of 1, x, x squared, and so on. | Length 1 to 4097. Each must be finite. |
| `out` | array reference of numbers | see Result | an empty list to fill. | It must have the same length as `a`. |

- **Result:** nothing (`undef`): the function fills the array that you give it. The Chebyshev coefficients, in `out`.
- **Single precision:** `series_from_monomial_f32` takes the same arguments. It rounds inputs and callback results to a 32-bit `float`.
- **Errors:** `a` is empty or longer than 4097, a number is not finite, or `out` has a different length.
  - `Math::RiceMath::Cheb::Error::EmptySlice`: see the cases above. Correct it: Pass at least one number.
  - `Math::RiceMath::Cheb::Error::TooLarge`: see the cases above. Correct it: Use at most 4097 numbers (at most 256 for a degree or an order).
  - `Math::RiceMath::Cheb::Error::InvalidInput`: see the cases above. Correct it: Pass finite numbers, and keep each number inside the range in the Inputs table.
  - `Math::RiceMath::Cheb::Error::LengthMismatch`: see the cases above. Correct it: Give `out` the length that the Inputs table states.
- **Example:**

```perl
my @out = (0) x 3;
series_from_monomial( [ 1, 2, 3 ], \@out );
printf "[%s]\n", join ' ', map { sprintf '%.6f', $_ } @out;
```

```text
[2.500000 2.000000 1.500000]
```

- **Method:** It converts each power of x with the Chebyshev recurrence. Large lengths can lose accuracy.

### `series_to_monomial`

- **In plain words:** Turns a Chebyshev series into a list of powers of x. Use it when you need a plain polynomial.
- **Call:** `series_to_monomial(\@coeffs, \@out, \@work);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `coeffs` | array reference of numbers | units of the curve | the series. | Length 1 to 4097. Each must be finite. |
| `out` | array reference of numbers | see Result | an empty list to fill. | It must have the same length as `coeffs`. |
| `work` | array reference of numbers | none (spare space) | a work slice with at least 2 times n entries, where n is the length of `coeffs`. | none |

- **Result:** nothing (`undef`): the function fills the array that you give it. The coefficients of 1, x, x squared, and so on, in `out`.
- **Single precision:** `series_to_monomial_f32` takes the same arguments. It rounds inputs and callback results to a 32-bit `float`.
- **Errors:** `coeffs` is empty or longer than 4097, a coefficient is not finite, `out` has a different length, or `work` is too short.
  - `Math::RiceMath::Cheb::Error::EmptySlice`: see the cases above. Correct it: Pass at least one number.
  - `Math::RiceMath::Cheb::Error::TooLarge`: see the cases above. Correct it: Use at most 4097 numbers (at most 256 for a degree or an order).
  - `Math::RiceMath::Cheb::Error::InvalidInput`: see the cases above. Correct it: Pass finite numbers, and keep each number inside the range in the Inputs table.
  - `Math::RiceMath::Cheb::Error::LengthMismatch`: see the cases above. Correct it: Give `out` the length that the Inputs table states.
  - `Math::RiceMath::Cheb::Error::SliceTooShort`: see the cases above. Correct it: Give the work slice or output at least the length that the Inputs table states.
- **Example:**

```perl
my @out  = (0) x 3;
my @work = (0) x 6;
series_to_monomial( [ 2.5, 2, 1.5 ], \@out, \@work );
printf "[%s]\n", join ' ', map { sprintf '%.6f', $_ } @out;
```

```text
[1.000000 2.000000 3.000000]
```

- **Method:** It builds each Chebyshev term from the recurrence and adds them up.

#### Dividing and composing series

### `series_quotient`

- **In plain words:** Divides one series by another. Use it when you divide two curves on the interval from -1 to 1.
- **Call:** `series_quotient(\@a, \@b, \@coeffs, \@work);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | array reference of numbers | units of the curve | the top series. | none |
| `b` | array reference of numbers | units of the curve | the bottom series. | It must not be zero anywhere on the interval. Length 1 to 4097, each must be finite. |
| `coeffs` | array reference of numbers | units of the curve | an empty list to fill. | Its length n is the number of terms of the answer. |
| `work` | array reference of numbers | none (spare space) | a work slice with at least 2 times n entries. | none |

- **Result:** nothing (`undef`): the function fills the array that you give it. The coefficients of the quotient, in `coeffs`.
- **Single precision:** `series_quotient_f32` takes the same arguments. It rounds inputs and callback results to a 32-bit `float`.
- **Errors:** `a`, `b` or `coeffs` is empty, longer than 4097, or holds a number that is not finite, `work` is too short, or `b` is zero or gives a quotient that is not finite.
  - `Math::RiceMath::Cheb::Error::EmptySlice`: see the cases above. Correct it: Pass at least one number.
  - `Math::RiceMath::Cheb::Error::TooLarge`: see the cases above. Correct it: Use at most 4097 numbers (at most 256 for a degree or an order).
  - `Math::RiceMath::Cheb::Error::InvalidInput`: see the cases above. Correct it: Pass finite numbers, and keep each number inside the range in the Inputs table.
  - `Math::RiceMath::Cheb::Error::SliceTooShort`: see the cases above. Correct it: Give the work slice or output at least the length that the Inputs table states.
- **Example:**

```perl
my @coeffs = (0) x 4;
my @work   = (0) x 8;
series_quotient( [1], [ 2, 0.5 ], \@coeffs, \@work );
printf "[%s]\n", join ' ', map { sprintf '%.6f', $_ } @coeffs;
```

```text
[0.516402 -0.131217 0.016931 -0.002116]
```

- **Method:** It reads both series at the second-kind points, divides, and converts the result to coefficients.

### `series_compose`

- **In plain words:** Puts one series inside another. Use it to get f of g of x.
- **Call:** `series_compose(\@f, \@g, \@coeffs, \@work);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `f` | array reference of numbers | returns units of the curve | the outer series. | none |
| `g` | array reference of numbers | none (unit coordinate) | the inner series. | Its values must stay between -1 and 1. Length 1 to 4097, each must be finite. |
| `coeffs` | array reference of numbers | units of the curve | an empty list to fill. | Its length n is the number of terms of the answer. |
| `work` | array reference of numbers | none (spare space) | a work slice with at least 2 times n entries. | none |

- **Result:** nothing (`undef`): the function fills the array that you give it. The coefficients of f of g, in `coeffs`.
- **Single precision:** `series_compose_f32` takes the same arguments. It rounds inputs and callback results to a 32-bit `float`.
- **Errors:** `f`, `g` or `coeffs` is empty, longer than 4097, or holds a number that is not finite, `work` is too short, or `g` leaves the range -1 to 1.
  - `Math::RiceMath::Cheb::Error::EmptySlice`: see the cases above. Correct it: Pass at least one number.
  - `Math::RiceMath::Cheb::Error::TooLarge`: see the cases above. Correct it: Use at most 4097 numbers (at most 256 for a degree or an order).
  - `Math::RiceMath::Cheb::Error::InvalidInput`: see the cases above. Correct it: Pass finite numbers, and keep each number inside the range in the Inputs table.
  - `Math::RiceMath::Cheb::Error::SliceTooShort`: see the cases above. Correct it: Give the work slice or output at least the length that the Inputs table states.
- **Example:**

```perl
my @coeffs = (0) x 2;
my @work   = (0) x 4;
series_compose( [ 1, 1 ], [ 0.5, 0.25 ], \@coeffs, \@work );
printf "[%s]\n", join ' ', map { sprintf '%.6f', $_ } @coeffs;
```

```text
[1.500000 0.250000]
```

- **Method:** It reads g at the second-kind points, reads f at those values, and converts the result to coefficients.

#### Roots, extrema and eigenvalues

### `hessenberg_eigenvalues`

- **In plain words:** Finds the eigenvalues of a square table of numbers that has zeros below its first lower diagonal. Use it when you already have such a table.
- **Call:** `hessenberg_eigenvalues(\@h, $n, \@re, \@im);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `h` | array reference of numbers | units of the table | the table, as n times n numbers, row by row. | The function changes it. Numbers on and above the first lower diagonal must be finite. |
| `n` | integer | count | the size, from 1 to 256. | none |
| `re` | array reference of numbers | units of the eigenvalues | an empty list of length n for the real parts. | none |
| `im` | array reference of numbers | units of the eigenvalues | an empty list of length n for the imaginary parts. | none |

- **Result:** nothing (`undef`): the function fills the array that you give it. The eigenvalues, as real parts in `re` and imaginary parts in `im`.
- **Single precision:** `hessenberg_eigenvalues_f32` takes the same arguments. It rounds inputs and callback results to a 32-bit `float`.
- **Errors:** `n` is 0 or above 256, a list has the wrong length, a number is not finite, or the iteration does not finish in 30 times n steps.
  - `Math::RiceMath::Cheb::Error::TooLarge`: see the cases above. Correct it: Use at most 4097 numbers (at most 256 for a degree or an order).
  - `Math::RiceMath::Cheb::Error::InvalidInput`: see the cases above. Correct it: Pass finite numbers, and keep each number inside the range in the Inputs table.
  - `Math::RiceMath::Cheb::Error::LengthMismatch`: see the cases above. Correct it: Give `out` the length that the Inputs table states.
  - `Math::RiceMath::Cheb::Error::NoConvergence`: see the cases above. Correct it: Use a larger tolerance, or check that the input is a smooth curve.
- **Example:**

```perl
my @h  = ( 2, 1, 1, 2 );    # a 2 by 2 table, row by row
my @re = (0) x 2;
my @im = (0) x 2;
hessenberg_eigenvalues( \@h, 2, \@re, \@im );
printf "[%s] [%s]\n", join( ' ', map { sprintf '%.6f', $_ } @re ), join( ' ', map { sprintf '%.6f', $_ } @im );
```

```text
[1.000000 3.000000] [0.000000 0.000000]
```

- **Method:** It uses the shifted QR method. ---

### `roots`

- **In plain words:** Finds the places where a curve equals zero. Use it when you ask where a value reaches a level. Subtract the level from the series first.
- **Call:** `my $count = roots($interval, \@coeffs, \@out, \@work);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `interval` | array reference `[a, b]` | units of the interval | the range of the series. | none |
| `coeffs` | array reference of numbers | units of the curve | the series. | Each must be finite, and not all zero. The degree is the position of the last coefficient that is not tiny. It must be at most 256. |
| `out` | array reference of numbers | see Result | an empty list to fill. | It must hold at least d entries, where d is the degree. |
| `work` | array reference of numbers | none (spare space) | a work slice with at least d times d plus 2 times d entries. | none |

- **Result:** an integer. The number of real roots found. The roots are in the start of `out`, in rising order, in the units of the interval.
- **Single precision:** `roots_f32` takes the same arguments. It rounds inputs and callback results to a 32-bit `float`.
- **Errors:** `coeffs` has a number that is not finite, is empty, is longer than 4097, or is all zero. It also fails when the degree is above 256, `out` or `work` is too short, or the eigenvalue step does not finish.
  - `Math::RiceMath::Cheb::Error::EmptySlice`: see the cases above. Correct it: Pass at least one number.
  - `Math::RiceMath::Cheb::Error::TooLarge`: see the cases above. Correct it: Use at most 4097 numbers (at most 256 for a degree or an order).
  - `Math::RiceMath::Cheb::Error::InvalidInput`: see the cases above. Correct it: Pass finite numbers, and keep each number inside the range in the Inputs table.
  - `Math::RiceMath::Cheb::Error::SliceTooShort`: see the cases above. Correct it: Give the work slice or output at least the length that the Inputs table states.
  - `Math::RiceMath::Cheb::Error::NoConvergence`: see the cases above. Correct it: Use a larger tolerance, or check that the input is a smooth curve.
- **Example:**

```perl
my @out  = (0);
my @work = (0) x 3;
my $n = roots( [ -1, 1 ], [ 0.25, 1 ], \@out, \@work );
printf "%d [%s]\n", $n, join ' ', map { sprintf '%.6f', $_ } @out[ 0 .. $n - 1 ];
```

```text
1 [-0.250000]
```

- **Method:** It builds a small table from the series and finds its eigenvalues. It keeps the real ones inside the interval.

### `series_extrema`

- **In plain words:** Finds the lowest and the highest value of a curve on its interval. Use it when you want to know the range of a curve.
- **Call:** `my $extrema = series_extrema($interval, \@coeffs, \@work);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `interval` | array reference `[a, b]` | units of the interval | the range of the series. | none |
| `coeffs` | array reference of numbers | units of the curve | the series. | Each must be finite. The degree must be at most 256. |
| `work` | array reference of numbers | none (spare space) | a work slice with at least n plus d times d plus 2 times d entries, where n is the length of `coeffs` and d is the degree. | none |

- **Result:** an array reference with 4 numbers. Four numbers: the place of the lowest value, the lowest value, the place of the highest value, and the highest value. When values tie, the smallest place wins.
- **Single precision:** `series_extrema_f32` takes the same arguments. It rounds inputs and callback results to a 32-bit `float`.
- **Errors:** `coeffs` has a number that is not finite, is empty, or is longer than 4097. It also fails when the degree is above 256, `work` is too short, or the eigenvalue step does not finish.
  - `Math::RiceMath::Cheb::Error::EmptySlice`: see the cases above. Correct it: Pass at least one number.
  - `Math::RiceMath::Cheb::Error::TooLarge`: see the cases above. Correct it: Use at most 4097 numbers (at most 256 for a degree or an order).
  - `Math::RiceMath::Cheb::Error::InvalidInput`: see the cases above. Correct it: Pass finite numbers, and keep each number inside the range in the Inputs table.
  - `Math::RiceMath::Cheb::Error::SliceTooShort`: see the cases above. Correct it: Give the work slice or output at least the length that the Inputs table states.
  - `Math::RiceMath::Cheb::Error::NoConvergence`: see the cases above. Correct it: Use a larger tolerance, or check that the input is a smooth curve.
- **Example:**

```perl
my @work = (0) x 12;
my $ext = series_extrema( [ 0, 2 ], [ 1.5, 0, 0.5 ], \@work );
printf "[%s]\n", join ' ', map { sprintf '%.6f', $_ } @{$ext};
```

```text
[1.000000 1.000000 0.000000 2.000000]
```

- **Method:** It checks the ends and the roots of the derivative series.

#### Fast transforms and amplitude and phase

### `fast_work_len`

**In plain words:** Gives the work array length for a fast transform.

**Inputs:** `n`: an integer from 1 to 16777216.

**Result:** A count of numbers for the work array.

**It fails when:** `n` is zero (`EmptySlice`) or above the limit (`TooLarge`).

**Method:** Calls the C work length function. The count serves all four fast transforms.

```perl
print fast_work_len(3), "\n";
```

```text
76
```

### `values_to_coeffs_fast`

- **In plain words:** Turns n readings of a function into the n numbers of its series, with a fast cosine transform. Use it for long lists. It does the work of `values_to_coeffs`.
- **Call:** `values_to_coeffs_fast(\@values, \@coeffs, \@work);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | array reference of numbers | units of the curve | readings at the second-kind points, in rising order. | Length 1 to 16777216. Each must be finite. |
| `coeffs` | array reference of numbers | units of the curve | an empty list to fill. | It must have the same length as `values`. |
| `work` | array reference of numbers | none | a work slice. | At least 2 times l plus 4 times p entries, where l is 2 times n and p is the smallest power of 2 that is at least 2 times l minus 1. For n = 3 this is 76. |

- **Result:** nothing (`undef`): the function fills the array that you give it. The coefficients of the series, in `coeffs`.
- **Single precision:** `values_to_coeffs_fast_f32` takes the same arguments. It rounds inputs and callback results to a 32-bit `float`.
- **Errors:** `values` is empty or longer than 16777216, a value is not finite, `coeffs` has a different length, or `work` is too short.
  - `Math::RiceMath::Cheb::Error::EmptySlice`: see the cases above. Correct it: Pass at least one number.
  - `Math::RiceMath::Cheb::Error::TooLarge`: see the cases above. Correct it: Use at most 16777216 numbers.
  - `Math::RiceMath::Cheb::Error::InvalidInput`: see the cases above. Correct it: Pass finite numbers, and keep each number inside the range in the Inputs table.
  - `Math::RiceMath::Cheb::Error::LengthMismatch`: see the cases above. Correct it: Give `out` the length that the Inputs table states.
  - `Math::RiceMath::Cheb::Error::SliceTooShort`: see the cases above. Correct it: Give the work slice or output at least the length that the Inputs table states.
- **Example:**

```perl
my @coeffs = (0) x 3;
my @work   = (0) x 76;
values_to_coeffs_fast( [ 1, 0, 1 ], \@coeffs, \@work );
printf "[%s]\n", join ' ', map { sprintf '%.6f', $_ } @coeffs;
```

```text
[0.500000 -0.000000 0.500000]
```

- **Method:** It applies a fast cosine transform. The result matches `values_to_coeffs` to rounding.

### `values_first_to_coeffs_fast`

- **In plain words:** Turns n readings of a function into the n numbers of its series, with a fast cosine transform. The readings come from the first-kind points. It does the work of `values_first_to_coeffs`.
- **Call:** `values_first_to_coeffs_fast(\@values, \@coeffs, \@work);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | array reference of numbers | units of the curve | readings at the first-kind points, in rising order. | Length 1 to 16777216. Each must be finite. |
| `coeffs` | array reference of numbers | units of the curve | an empty list to fill. | It must have the same length as `values`. |
| `work` | array reference of numbers | none | a work slice. | At least 2 times l plus 4 times p entries, where l is 2 times n and p is the smallest power of 2 that is at least 2 times l minus 1. For n = 3 this is 76. |

- **Result:** nothing (`undef`): the function fills the array that you give it. The coefficients of the series, in `coeffs`.
- **Single precision:** `values_first_to_coeffs_fast_f32` takes the same arguments. It rounds inputs and callback results to a 32-bit `float`.
- **Errors:** `values` is empty or longer than 16777216, a value is not finite, `coeffs` has a different length, or `work` is too short.
  - `Math::RiceMath::Cheb::Error::EmptySlice`: see the cases above. Correct it: Pass at least one number.
  - `Math::RiceMath::Cheb::Error::TooLarge`: see the cases above. Correct it: Use at most 16777216 numbers.
  - `Math::RiceMath::Cheb::Error::InvalidInput`: see the cases above. Correct it: Pass finite numbers, and keep each number inside the range in the Inputs table.
  - `Math::RiceMath::Cheb::Error::LengthMismatch`: see the cases above. Correct it: Give `out` the length that the Inputs table states.
  - `Math::RiceMath::Cheb::Error::SliceTooShort`: see the cases above. Correct it: Give the work slice or output at least the length that the Inputs table states.
- **Example:**

```perl
my @coeffs = (0) x 3;
my @work   = (0) x 76;
values_first_to_coeffs_fast( [ 1, 0, 1 ], \@coeffs, \@work );
printf "[%s]\n", join ' ', map { sprintf '%.6f', $_ } @coeffs;
```

```text
[0.666667 -0.000000 0.666667]
```

- **Method:** It applies a fast cosine transform. The result matches `values_first_to_coeffs` to rounding.

### `coeffs_to_values_fast`

- **In plain words:** Turns the numbers of a series back into readings at the second-kind points, with a fast cosine transform. It does the work of `coeffs_to_values`.
- **Call:** `coeffs_to_values_fast(\@coeffs, \@values, \@work);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `coeffs` | array reference of numbers | units of the curve | the series. | Length 1 to 16777216. Each must be finite. |
| `values` | array reference of numbers | units of the curve | an empty list to fill. | It must have the same length as `coeffs`. |
| `work` | array reference of numbers | none | a work slice. | At least 2 times l plus 4 times p entries, where l is 2 times n and p is the smallest power of 2 that is at least 2 times l minus 1. For n = 3 this is 76. |

- **Result:** nothing (`undef`): the function fills the array that you give it. The readings at the second-kind points, in `values`.
- **Single precision:** `coeffs_to_values_fast_f32` takes the same arguments. It rounds inputs and callback results to a 32-bit `float`.
- **Errors:** `coeffs` is empty or longer than 16777216, a value is not finite, `values` has a different length, or `work` is too short.
  - `Math::RiceMath::Cheb::Error::EmptySlice`: see the cases above. Correct it: Pass at least one number.
  - `Math::RiceMath::Cheb::Error::TooLarge`: see the cases above. Correct it: Use at most 16777216 numbers.
  - `Math::RiceMath::Cheb::Error::InvalidInput`: see the cases above. Correct it: Pass finite numbers, and keep each number inside the range in the Inputs table.
  - `Math::RiceMath::Cheb::Error::LengthMismatch`: see the cases above. Correct it: Give `out` the length that the Inputs table states.
  - `Math::RiceMath::Cheb::Error::SliceTooShort`: see the cases above. Correct it: Give the work slice or output at least the length that the Inputs table states.
- **Example:**

```perl
my @values = (0) x 3;
my @work   = (0) x 76;
coeffs_to_values_fast( [ 0.5, 0, 0.5 ], \@values, \@work );
printf "[%s]\n", join ' ', map { sprintf '%.6f', $_ } @values;
```

```text
[1.000000 0.000000 1.000000]
```

- **Method:** It applies a fast cosine transform. The result matches `coeffs_to_values` to rounding.

### `coeffs_to_values_first_fast`

- **In plain words:** Turns the numbers of a series back into readings at the first-kind points, with a fast cosine transform. It does the work of `coeffs_to_values_first`.
- **Call:** `coeffs_to_values_first_fast(\@coeffs, \@values, \@work);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `coeffs` | array reference of numbers | units of the curve | the series. | Length 1 to 16777216. Each must be finite. |
| `values` | array reference of numbers | units of the curve | an empty list to fill. | It must have the same length as `coeffs`. |
| `work` | array reference of numbers | none | a work slice. | At least 2 times l plus 4 times p entries, where l is 2 times n and p is the smallest power of 2 that is at least 2 times l minus 1. For n = 3 this is 76. |

- **Result:** nothing (`undef`): the function fills the array that you give it. The readings at the first-kind points, in `values`.
- **Single precision:** `coeffs_to_values_first_fast_f32` takes the same arguments. It rounds inputs and callback results to a 32-bit `float`.
- **Errors:** `coeffs` is empty or longer than 16777216, a value is not finite, `values` has a different length, or `work` is too short.
  - `Math::RiceMath::Cheb::Error::EmptySlice`: see the cases above. Correct it: Pass at least one number.
  - `Math::RiceMath::Cheb::Error::TooLarge`: see the cases above. Correct it: Use at most 16777216 numbers.
  - `Math::RiceMath::Cheb::Error::InvalidInput`: see the cases above. Correct it: Pass finite numbers, and keep each number inside the range in the Inputs table.
  - `Math::RiceMath::Cheb::Error::LengthMismatch`: see the cases above. Correct it: Give `out` the length that the Inputs table states.
  - `Math::RiceMath::Cheb::Error::SliceTooShort`: see the cases above. Correct it: Give the work slice or output at least the length that the Inputs table states.
- **Example:**

```perl
my @values = (0) x 3;
my @work   = (0) x 76;
coeffs_to_values_first_fast( [ 0.5, 0, 0.5 ], \@values, \@work );
printf "[%s]\n", join ' ', map { sprintf '%.6f', $_ } @values;
```

```text
[0.750000 0.000000 0.750000]
```

- **Method:** It applies a fast cosine transform. The result matches `coeffs_to_values_first` to rounding.

### `amplitude_phase`

- **In plain words:** Turns a real part and an imaginary part, each with a standard deviation, into the size and the angle of the complex number, with their standard deviations. Use it when you read a wave and want its amplitude and phase.
- **Call:** `amplitude_phase($re, $re_std, $im, $im_std, \@out);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `re` | number | units of the data | the real part. | Must be finite. |
| `re_std` | number | units of the data | the standard deviation of `re`. | Finite, zero or more. |
| `im` | number | units of the data | the imaginary part. | Must be finite. |
| `im_std` | number | units of the data | the standard deviation of `im`. | Finite, zero or more. |
| `out` | array reference of numbers | amplitude and phase | an empty list to fill. | It must hold 4 entries. |

- **Result:** nothing (`undef`): the function fills the array that you give it. In `out`: the amplitude, its standard deviation, the phase in radians (from -pi to pi), and its standard deviation.
- **Single precision:** `amplitude_phase_f32` takes the same arguments. It rounds inputs and callback results to a 32-bit `float`.
- **Errors:** a part is not finite, a standard deviation is negative or not finite, `out` does not hold 4 entries, or the amplitude is not larger than its noise.
  - `Math::RiceMath::Cheb::Error::InvalidInput`: see the cases above. Correct it: Pass finite numbers, and keep each number inside the range in the Inputs table.
  - `Math::RiceMath::Cheb::Error::LengthMismatch`: see the cases above. Correct it: Give `out` the length that the Inputs table states.
  - `Math::RiceMath::Cheb::Error::SliceTooShort`: see the cases above. Correct it: Give the work slice or output at least the length that the Inputs table states.
- **Example:**

```perl
my @out = (0) x 4;
amplitude_phase( 3, 0, 4, 0, \@out );
printf "[%s]\n", join ' ', map { sprintf '%.6f', $_ } @out;
```

```text
[5.000000 0.000000 0.927295 0.000000]
```

- **Method:** It takes the length and the angle of the complex number, and passes the noise through them.

## Errors

A nonzero C status throws an object that derives from `Math::RiceMath::Cheb::Error`. Catch it with `eval`. Save `$@` at once, then use `ref` and `->isa` to check its class. The Quick start shows this. The class names start with `Math::RiceMath::Cheb::Error::`.

| Subclass | Kind | Meaning |
|---|---|---|
| `InvalidInput` | 1 | A number is outside its range, or not finite |
| `TooLarge` | 2 | A length or an order is above its limit |
| `LengthMismatch` | 3 | Array lengths differ |
| `SliceTooShort` | 4 | An output or work array is too short |
| `EmptySlice` | 5 | An array is empty |
| `NoConvergence` | 6 | The method did not finish |
| `NullPointer` | 7 | C received a null pointer with a positive length |
| `Panic` | 8 | C caught a Rust panic |
| `UnknownError` | 9 | Unknown C error |
| `LibraryNotFound` | no C call | The shared library is missing |

- Accessors: `status`, `kind`, `kind_name`, `field`, `reason`, `position`, `expected`, `found`, `index`, `expected_value`, `found_value`, and `message`.
- `field` keeps the Rust core name, such as `coeffs`.
- `position` is the zero-based C argument position, or -1 when absent.
- A detail number that C did not set is `undef`.
- String conversion gives `message`. `LibraryNotFound` gives a message with the selected and default paths.
- A callback exception is caught before it crosses C. After the C call, the binding throws that same exception again. It may be a string or an object.
- A wrong Perl argument count throws a text error before the C call.

## Number types

- Perl numbers are converted to C `double` in the `f64` forms. They are rounded to C `float` in the `_f32` forms.
- A count or an order, such as `m` or `n`, is an integer.
- Arrays hold plain Perl numbers. On success, the binding copies writable arrays back.
- Points and values use rising point order.

## Accuracy

The tests replay results of the Rust core for a set of inputs, in both forms. They compare the bits of each result, the status codes, and the error details. For equal input bits and callback values, the results equal the Rust core bits, so the largest difference is zero for those inputs. The `_f32` forms round inputs and callback results to `float` first. The tests are not an error guarantee for other inputs.

## Release notes

Newest first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-cheb/blob/main/CHANGELOG.d/_frame.md).

- **Install.** Run `cpanm Math::RiceMath::Cheb`. If the registry does not have this version, build it from the source in `perl/lib/`: as the Install section shows.
- New: `values_to_coeffs_fast`, `values_first_to_coeffs_fast`, `coeffs_to_values_fast`, `coeffs_to_values_first_fast` and `amplitude_phase`, each with an `_f32` form.
- Every routine has an `f64` form and an `_f32` form. Errors are exception objects.
- Rust crate `ricemath-cheb` 0.1.1 (2026-12-08): the routines that this page uses have the same behaviour as in 0.1.0.
- Rust crate `ricemath-cheb` 0.1.0 (2026-12-07): first release of the routines that this page describes.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-cheb/issues).

## Best polynomial (Remez method)

`minimax_work_len($degree)` gives the length of `work`. `minimax($f, [$a, $b], $tol, $max_iter, \@coeffs, \@work)` fills `@coeffs` (degree + 1 numbers) and returns a hash reference with `levelled_error`, `max_error`, `iterations` and `status` (0 converged, 1 rounding limit). `minimax_weighted($f, $w, ...)` takes a weight. Each has an `_f32` form. An exception in a callback is thrown again after the C call.

## Technical notes

This section is for maintainers.

### Why this route

FFI::Platypus calls the shared C library without a Perl extension build. The runtime dependencies are FFI::Platypus and Alien::RiceMath. The Rust core supplies the numeric routines through [the C API](https://github.com/ricemath/ricemath-cheb/blob/main/docs/c-api.md). The binding copies Perl arrays into C arrays. On success, it copies writable arrays back. Each call has its own result, error detail, and callback storage. For equal input bits and callback values, the results have the Rust core bits. The `_f32` forms round inputs and callback results to C `float`.

### Library loading

The loader uses `target/release/libricemath_cheb_capi.so` on Linux and `target/release/libricemath_cheb_capi.dylib` on macOS by default. Set `RICEMATH_CHEB_LIB` to the full path of another shared library to select it. Use this variable after you install the Perl dist outside the checkout. Use `-Iperl/lib` for source checkout commands, or add `perl/lib` to `PERL5LIB`. Import alone does not load the shared library. A missing library throws `Math::RiceMath::Cheb::Error::LibraryNotFound` on the first numeric call.

To build a local dist tarball, run these commands in a copy of `perl/`. They do not publish the dist. Tests need Test2::V0, and the full test suite also needs the repository documents and reference results.

```sh
perl Makefile.PL
make distcheck
make dist
```

### Lint and tests

Run `tools/gate.sh` from the repository root. Its last line must be `GATE GREEN`. The Perl steps are:

- `perl -Iperl/lib -c` on every Perl source, and `podchecker` on the modules.
- `perlcritic --profile perl/.perlcriticrc` at severity 3.
- `perltidy --profile=perl/.perltidyrc -st` with no output change.
- Build the C library and emit the Rust reference results.
- Run `prove -I perl/lib -r perl/t` with `RICEMATH_CHEB_LIB` and `RICEMATH_CHEB_RESULTS` set to the library and reference result paths.

The gate reports a skip if a lint tool, FFI::Platypus, or Test2::V0 is missing. A lint exception must use `## no critic (Policy::Name) -- reason`.

- `perl/t/10-replay.t` checks reference bits, status codes, and detail fields.
- `perl/t/20-docs.t` runs the first program of the Quick start and compares each output line. It also runs each example of the Functions section and compares its output with the text block after it. It checks that the index names all exported names.
- `perl/t/21-dist.t` copies `perl/` to a temporary directory outside the checkout. It runs `perl Makefile.PL`, `make distcheck`, and `make dist` there, then checks the tarball members. It skips with a reason when `make` is missing. It leaves no dist files in the checkout.

The sample outputs of the function examples come from the same calls in the Go package, which has the same results as the Rust core to the printed digits.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-cheb/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-cheb/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
