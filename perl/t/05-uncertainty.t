package main;
use strict;
use warnings;
use Test2::V0;
use FindBin              qw($Bin);
use Math::RiceMath::Cheb qw(
    values_to_coeffs values_to_coeffs_u values_to_coeffs_u_f32
    coeffs_to_values coeffs_to_values_u coeffs_to_values_u_f32
    eval_series eval_series_u eval_series_u_f32 amplitude_phase
);
use Math::RiceMath::Cheb::FFI;

my $have_lib = eval { Math::RiceMath::Cheb::FFI::find_library() };
plan( skip_all => 'ricemath-cheb-capi C library not found: set RICEMATH_CHEB_LIB' ) if !$have_lib;

my @v = ( 1, 4, 2, 8, 5 );
my ( @c, @cs, @plain ) = ();
@c = @cs = @plain = (0) x 5;
values_to_coeffs_u( \@v, [0], \@c, \@cs );
values_to_coeffs( \@v, \@plain );
is( \@c, \@plain,
    'Given zero deviations, when values_to_coeffs_u runs, then it equals values_to_coeffs' );
is( \@cs, [ (0) x 5 ], 'Given zero deviations, then the coefficient deviations are zero' );

my ( @back, @backs, @backplain ) = ();
@back = @backs = @backplain = (0) x 5;
coeffs_to_values_u( \@c, [0.1], \@back, \@backs );
coeffs_to_values( \@c, \@backplain );
is( \@back, \@backplain,
    'Given coefficients, when coeffs_to_values_u runs, then it equals coeffs_to_values' );
ok( ( !grep { $_ <= 0 } @backs ),
    'Given a positive deviation, then each value deviation is positive' );

my ( $value, $spread ) = eval_series_u( [ 0, 0, 1 ], [ 0.1, 0.1, 0.1 ], 0.5 );
is( $value,
    eval_series( [ 0, 0, 1 ], 0.5 ),
    'Given T2, when eval_series_u runs, then the value equals eval_series'
);
ok( abs( $spread - 0.1 * sqrt(1.5) ) < 1e-14, 'Given T2, then the deviation is 0.1 sqrt(1.5)' );

my @f  = (0) x 3;
my @fs = (0) x 3;
values_to_coeffs_u_f32( [ 1, 2, 4 ], [0], \@f, \@fs );
is( \@fs, [ 0, 0, 0 ], 'Given float numbers, when values_to_coeffs_u_f32 runs, then it works' );
coeffs_to_values_u_f32( [ 1, 2, 4 ], [0], \@f, \@fs );
my ($single) = eval_series_u_f32( [ 1, 2 ], [0], 0 );
is( $single, 1, 'Given float numbers, when eval_series_u_f32 runs, then it works' );

my @out = (0) x 4;
amplitude_phase( 3, 0, 4, 0, \@out );
is( $out[0], 5, 'Given 3 + 4i, when amplitude_phase runs, then the amplitude is 5' );

# Invalid input: the error class of the folder.
my @short = (0) x 2;
ok( !eval { values_to_coeffs_u( [ 1, 2, 3 ], [0], \@short, [ 0, 0, 0 ] ); 1 }
        && ref $@
        && $@->isa('Math::RiceMath::Cheb::Error::LengthMismatch'),
    'Given a short output, when values_to_coeffs_u runs, then LengthMismatch'
);
ok( !eval { eval_series_u( [1], [-1], 0 ); 1 }
        && ref $@
        && $@->isa('Math::RiceMath::Cheb::Error::InvalidInput'),
    'Given a negative deviation, when eval_series_u runs, then InvalidInput'
);
ok( !eval { coeffs_to_values_u( [], [0], [], [] ); 1 }
        && ref $@
        && $@->isa('Math::RiceMath::Cheb::Error::EmptySlice'),
    'Given no numbers, when coeffs_to_values_u runs, then EmptySlice'
);
ok( !eval { amplitude_phase( 1, 1, 1, 1, [ 0, 0, 0, 0 ] ); 1 }
        && ref $@
        && $@->isa('Math::RiceMath::Cheb::Error::InvalidInput'),
    'Given a small amplitude, when amplitude_phase runs, then InvalidInput'
);
done_testing;
1;
