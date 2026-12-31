# Math::RiceMath::Cheb

This module calculates with Chebyshev series. It binds the ricemath-cheb C library with FFI::Platypus.

## Install

The module is not on CPAN yet. For the steps from the source, see
https://github.com/ricemath/ricemath-cheb/blob/main/docs/perl.md

When the module is on CPAN, this command installs it:

    cpanm Math::RiceMath::Cheb

If the registry does not have this version, build it from the source. See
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
