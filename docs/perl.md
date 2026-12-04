# Perl binding

## Status

`Math::RiceMath::Cheb` is in `perl/lib/`. It is not on CPAN.
The dist does not contain the C library. Build that library before a numeric call.

## Why this route

FFI::Platypus calls the shared C library without a Perl extension build.
It is the only runtime dependency of this binding.
The Rust core supplies the numeric routines through [the C API](c-api.md).
The binding copies Perl arrays into C arrays. On success, it copies writable
arrays back. Each call has its own result, error detail, and callback storage.
For equal input bits and callback values, the results have the Rust core bits.
The `_f32` forms round inputs and callback results to C `float`.

## Setup

Use Perl 5.20 or later, FFI::Platypus 2.00 or later, and a Rust toolchain.
Run these commands from the repository root:

```sh
cargo build --offline --locked -j 2 --release -p ricemath-cheb-capi
perl -Iperl/lib perl/examples/example.pl
```

The loader uses `target/release/libricemath_cheb_capi.so` on Linux and
`target/release/libricemath_cheb_capi.dylib` on macOS by default.
Set `RICEMATH_CHEB_LIB` to the full path of another shared library to select it.
Use this variable after you install the Perl dist outside the checkout.
Use `-Iperl/lib` for source checkout commands, or add `perl/lib` to `PERL5LIB`.
A missing library throws `Math::RiceMath::Cheb::Error::LibraryNotFound` on the
first numeric call. Import alone does not load the shared library.

To build a local dist tarball, run these commands in a copy of `perl/`:

```sh
perl Makefile.PL
make distcheck
make dist
```

These commands do not publish the dist. Tests need Test2::V0.
The full test suite also needs the repository documents and reference results.

## API

Request names with `use Math::RiceMath::Cheb qw(eval_series);`.
No function is exported by default. `$Math::RiceMath::Cheb::VERSION` is the
binding version. Each function below has an f64 form and an `_f32` form.
The argument order and result type are the same in both forms.

An array argument is an array reference, such as `\@coeffs` or `[1, 2]`.
An interval is `[a, b]`, with finite ends and `a < b`.
Create output and work arrays with their required lengths before a call.
The binding does not size them for you. `undef` in the result column means
that the function writes the supplied arrays and returns `undef`.
`hessenberg_eigenvalues` also changes `h`, a flat matrix in row order.
A callback `f` is a code reference that takes one coordinate and returns a number.
Callbacks may call other routines with separate output and work arrays.
Do not share writable arrays between calls in progress.

| Functions | Arguments in order | Result |
|---|---|---|
| `chebyshev_points_first`, `chebyshev_points_first_f32` | out | undef; first-kind points |
| `chebyshev_points_second`, `chebyshev_points_second_f32` | out | undef; second-kind points |
| `eval_series`, `eval_series_f32` | coeffs, x | Value at unit coordinate x |
| `eval_series_on`, `eval_series_on_f32` | interval, coeffs, t | Value at interval coordinate t |
| `values_to_coeffs`, `values_to_coeffs_f32` | values, coeffs | undef; second-kind transform |
| `coeffs_to_values`, `coeffs_to_values_f32` | coeffs, values | undef; second-kind values |
| `values_first_to_coeffs`, `values_first_to_coeffs_f32` | values, coeffs | undef; first-kind transform |
| `coeffs_to_values_first`, `coeffs_to_values_first_f32` | coeffs, values | undef; first-kind values |
| `barycentric_weights_first`, `barycentric_weights_first_f32` | out | undef; first-kind weights |
| `barycentric_weights_second`, `barycentric_weights_second_f32` | out | undef; second-kind weights |
| `barycentric_eval`, `barycentric_eval_f32` | values, x | Interpolated value from second-kind samples |
| `barycentric_eval_first`, `barycentric_eval_first_f32` | values, x | Interpolated value from first-kind samples |
| `barycentric_derivative`, `barycentric_derivative_f32` | values, x | Unit-coordinate derivative from second-kind samples |
| `barycentric_derivative_first`, `barycentric_derivative_first_f32` | values, x | Unit-coordinate derivative from first-kind samples |
| `from_fn`, `from_fn_f32` | f, interval, coeffs, work | undef; fixed-length coefficients |
| `from_fn_adaptive`, `from_fn_adaptive_f32` | f, interval, tol, coeffs, work | Count of valid leading coefficients |
| `derivative`, `derivative_f32` | interval, coeffs, out | undef; derivative coefficients |
| `integral`, `integral_f32` | interval, coeffs, out | undef; integral coefficients, zero at a |
| `definite_integral`, `definite_integral_f32` | interval, coeffs | Integral over the interval |
| `derivative_at`, `derivative_at_f32` | interval, coeffs, t | Derivative at t |
| `derivative_n`, `derivative_n_f32` | interval, coeffs, m, out | undef; coefficients of derivative of order m |
| `integral_between`, `integral_between_f32` | interval, coeffs, u, v | Integral from u to v |
| `clenshaw_curtis_weights`, `clenshaw_curtis_weights_f32` | out | undef; second-kind quadrature weights |
| `fejer_weights`, `fejer_weights_f32` | out | undef; first-kind quadrature weights |
| `series_add`, `series_add_f32` | a, b, out | undef; sum coefficients |
| `series_multiply`, `series_multiply_f32` | a, b, out | undef; product cut to output length |
| `series_multiply_x`, `series_multiply_x_f32` | coeffs, out | undef; coefficients of x times the series |
| `series_from_monomial`, `series_from_monomial_f32` | a, out | undef; Chebyshev coefficients from powers of x |
| `series_to_monomial`, `series_to_monomial_f32` | coeffs, out, work | undef; coefficients of powers of x |
| `series_quotient`, `series_quotient_f32` | a, b, coeffs, work | undef; quotient coefficients |
| `series_compose`, `series_compose_f32` | f, g, coeffs, work | undef; composition coefficients; f and g are arrays |
| `hessenberg_eigenvalues`, `hessenberg_eigenvalues_f32` | h, n, re, im | undef; real and imaginary eigenvalue arrays |
| `roots`, `roots_f32` | interval, coeffs, out, work | Count of valid leading roots in out |
| `series_extrema`, `series_extrema_f32` | interval, coeffs, work | Array reference: min location, min value, max location, max value |

Points and values use rising point order. `MAX_LEN` is 4097 and `MAX_ORDER` is 256.
For output sizes, work lengths, and input limits, see
[the C routine table](c-api.md#routines). Perl omits the C result pointers,
callback context, and final detail argument. `series_extrema` supplies its own
four-element output array and returns it.

## Errors

A nonzero C status throws an object derived from `Math::RiceMath::Cheb::Error`.
Catch it with `eval`. Save `$@` at once, then use `ref` and `->isa` to check its
class. The example below shows this check. The subclasses use this prefix:
`Math::RiceMath::Cheb::Error::`.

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

Numeric error accessors are `status`, `kind`, `kind_name`, `field`, `reason`,
`position`, `expected`, `found`, `index`, `expected_value`, `found_value`,
and `message`. `field` keeps the Rust core name, such as `coeffs`.
`position` is the zero-based C argument position, or -1 when absent.
A detail number that C did not set is `undef`. String conversion gives `message`.
`LibraryNotFound` supplies a message with the selected and default paths.
A callback exception is caught before it crosses C. After the C call, the
binding throws that same exception again. It may be a string or an object.
A wrong Perl argument count throws a text error before the C call.

## Lint and tests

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

## Example

Run [the example](../perl/examples/example.pl) with the Setup command.
It makes f32 points, constructs the series of t squared on [0, 2], evaluates
and integrates it, finds a linear root, and catches an empty-array error.
The formatted output has a fixed number of decimal places.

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
