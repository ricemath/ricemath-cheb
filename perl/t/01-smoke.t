package main;
use strict;
use warnings;
use Test2::V0;
use Math::RiceMath::Cheb ();
use Math::RiceMath::Cheb::FFI;

is( [ Math::RiceMath::Cheb::FFI::library_names('MSWin32') ],
    [qw(ricemath_cheb_capi.dll libricemath_cheb_capi.dll)],
    'Given MSWin32, then the dll names are tried'
);
is( [ Math::RiceMath::Cheb::FFI::library_names('darwin') ],
    ['libricemath_cheb_capi.dylib'],
    'Given darwin, then the dylib name is used'
);
is( [ Math::RiceMath::Cheb::FFI::library_names('linux') ],
    ['libricemath_cheb_capi.so'],
    'Given linux, then the so name is used'
);
{
    local $ENV{RICEMATH_CHEB_LIB} = '/nonexistent/ricemath-missing-lib';
    my $error = dies { Math::RiceMath::Cheb::FFI::find_library() };
    isa_ok( $error, ['Math::RiceMath::Cheb::Error::LibraryNotFound'], 'Missing path throws' );
    like( "$error", qr/RICEMATH_CHEB_LIB/x,               'The message names the variable' );
    like( "$error", qr{ricemath/ricemath-cheb/releases}x, 'The message names the releases page' );
}
{
    local $ENV{RICEMATH_CHEB_LIB} = '/missing/ricemath-cheb';
    my $error = dies { Math::RiceMath::Cheb::FFI::instance() };
    isa_ok( $error, ['Math::RiceMath::Cheb::Error::LibraryNotFound'] );
    like(
        "$error",
        qr/RICEMATH_CHEB_LIB=.*releases/x,
        'missing library names the variable and releases'
    );
}
my $found = eval { Math::RiceMath::Cheb::FFI::find_library() };
if ($found) {
    my @points = (0) x 3;
    Math::RiceMath::Cheb::chebyshev_points_second( \@points );
    is( scalar @points, 3, 'Given the library, when points are made, then three values exist' );
    my $value = Math::RiceMath::Cheb::eval_series( [ 1, 0 ], 0.5 );
    is( $value, 1, 'Given a constant series, when evaluated, then the value is 1' );
}
else {
    diag 'Live FFI calls skipped: ricemath-cheb-capi C library not found: '
        . 'set RICEMATH_CHEB_LIB to its full path; '
        . 'get it from https://github.com/ricemath/ricemath-cheb/releases';
}
done_testing;
1;
