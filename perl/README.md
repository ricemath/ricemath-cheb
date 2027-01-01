# Math::RiceMath::Cheb

This module calculates with Chebyshev series. It binds the ricemath-cheb C library with FFI::Platypus.

## Install

Install the module with this command:

    cpanm Math::RiceMath::Cheb

If the registry does not have this version, build it from the source:

For the steps, see
https://github.com/ricemath/ricemath-cheb/blob/main/docs/perl.md.

The module needs the C library. Download a prebuilt archive from
https://github.com/ricemath/ricemath-cheb/releases. Set `RICEMATH_CHEB_LIB` to the path of the
library file (`.so`, `.dylib` or `.dll`).

## Example

    use strict;
    use warnings;
    use Math::RiceMath::Cheb qw(chebyshev_points_second);

    my @points = (0) x 3;
    chebyshev_points_second( \@points );
    print "@points\n";

See [docs/perl.md](https://github.com/ricemath/ricemath-cheb/blob/HEAD/docs/perl.md).

Use `fast_work_len(n)` to size the work array for any fast transform of `n` samples.
The count is the same for the double and single precision forms.
