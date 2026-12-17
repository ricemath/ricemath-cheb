package main;
use strict;
use warnings;
use Carp qw(croak);
use Test2::V0;
use Math::RiceMath::Cheb ();
use FindBin              qw($Bin);
use Math::RiceMath::Cheb::FFI;

# Skip when the C library is missing; 01-smoke.t checks the library-not-found error.
my $have_lib = eval { Math::RiceMath::Cheb::FFI::find_library() };
plan( skip_all =>
        'ricemath-cheb-capi C library not found: set RICEMATH_CHEB_LIB to its full path; get it from https://github.com/ricemath/ricemath-cheb/releases'
) if !$have_lib;

my @names = qw(barycentric_weights_second barycentric_weights_first barycentric_eval
    barycentric_eval_first barycentric_derivative barycentric_derivative_first roots
    series_extrema values_to_coeffs coeffs_to_values values_first_to_coeffs
    coeffs_to_values_first from_fn_adaptive from_fn series_quotient series_compose);
for my $name (@names) {
    for my $suffix ( q{}, q{_f32} ) {
        ok( Math::RiceMath::Cheb->can( $name . $suffix ),
            "Given the module, then $name$suffix exists"
        );
    }
}

sub inputs {
    my ( $base, $n ) = @_;
    my @args;
    my @out    = (0) x $n;
    my @work   = (0) x 33;
    my $values = $n == 1 ? [3] : [ 1, 2, 4 ];
    if ( $base =~ /weights/x )             { return ( \@out ); }
    if ( $base =~ /^barycentric_/x )       { return ( $values, 0.25 ); }
    if ( $base =~ /^(?:values|coeffs)_/x ) { return ( $values, \@out ); }

    if ( $base eq q{roots} ) {
        return ( [ -1, 1 ], $n == 1 ? [ 0.25, 1 ] : [ 0, 0, 1 ], \@out, \@work );
    }
    if ( $base eq q{series_extrema} )  { return ( [ -1, 1 ], $values,    \@work ); }
    if ( $base eq q{series_quotient} ) { return ( $values,   [2],        \@out, \@work ); }
    if ( $base eq q{series_compose} )  { return ( $values,   [ 0, 0.5 ], \@out, \@work ); }
    {
        my $f = $n == 1 ? sub { return 3 } : sub { return $_[0] * $_[0] };
        @args = ( $f, [ -1, 1 ] );
        if ( $base eq q{from_fn_adaptive} ) { @out = (0) x 33; push @args, 0.001; }
        push @args, \@out, \@work;
    }
    return @args;
}

sub vectors {

    # Expected bits in DATA come from one direct Rust core run, in both precisions.
    my @rows = <DATA>;
    for my $row ( map { split /;/x } @rows ) {
        chomp $row;
        my ( $name, $n, $expected ) = split /\t/x, $row;
        my $base = $name;
        $base =~ s/_f32$//x;
        my @args   = inputs( $base, $n );
        my $result = Math::RiceMath::Cheb->can($name)->(@args);
        my @actual
            = $base eq q{series_extrema}                   ? @{$result}
            : $base =~ /^barycentric_(?:eval|derivative)/x ? ($result)
            :                                                @{ $args[-1] };
        @actual = @{ $args[-2] } if $base =~ /^(?:roots|from_fn|series_quotient|series_compose)/x;
        unshift @actual, $result if $base eq q{roots} || $base eq q{from_fn_adaptive};
        my $format = $name =~ /_f32$/x ? q{f>} : q{d>};
        is( join( q{,}, map { unpack q{H*}, pack $format, $_ } @actual ),
            $expected, "Given valid input $n, when $name runs, then Rust bits match" );
    }
    return;
}

sub errors {
    for my $suffix ( q{}, q{_f32} ) {
        my @cases = (
            [ q{barycentric_eval}, [ [], 0 ], q{EmptySlice}, 261, q{values}, 0, undef, undef ],
            [   q{roots}, [ [ -1, 1 ], [0], [], [] ],
                q{InvalidInput}, 513, q{coeffs}, 1, undef, undef
            ],
            [ q{values_to_coeffs}, [ [1], [] ], q{LengthMismatch}, 515, q{coeffs}, 1, 1, 0 ],
            [   q{from_fn_adaptive}, [ sub { return 1 }, [ -1, 1 ], 0.001, [], [] ],
                q{SliceTooShort},    1284, q{coeffs}, 4, 33, 0
            ],
            [   q{from_fn}, [ sub { return 1 }, [ -1, 1 ], [0], [] ],
                q{SliceTooShort}, 1284, q{work}, 4, 1, 0
            ],
        );
        for my $case (@cases) {
            my ( $name, $args, $class, $status, $field, $position, $expected, $found ) = @{$case};
            my $error = dies { Math::RiceMath::Cheb->can( $name . $suffix )->( @{$args} ) };
            isa_ok( $error, [ q{Math::RiceMath::Cheb::Error::} . $class ] );
            is( [   $error->status,   $error->kind,     $error->field,
                    $error->position, $error->expected, $error->found
                ],
                [ $status, $status & 255, $field, $position, $expected, $found ],
                q{Given invalid input, when called, then C detail fields survive}
            );
            is( $error->reason,
                $class eq q{InvalidInput} ? q{must not all be zero} : q{},
                q{C reason survives}
            );
        }
        for my $name (qw(from_fn from_fn_adaptive)) {
            for my $exception ( "callback failed\n", bless( {}, q{CallbackFailure} ) ) {
                ## no critic (ErrorHandling::RequireCarping) -- Test unchanged callback exceptions.
                my @args = ( sub { die $exception }, [ -1, 1 ] );
                push @args, 0.001 if $name eq q{from_fn_adaptive};
                push @args, [ (0) x 33 ], [ (0) x 33 ];
                is( dies { Math::RiceMath::Cheb->can( $name . $suffix )->(@args) },
                    $exception, q{Given a dying callback, then the same exception returns} );
            }
            my @args
                = ( sub { return Math::RiceMath::Cheb::eval_series( [ 3, 1 ], $_[0] ) },
                [ -1, 1 ] );
            push @args, 0.001 if $name eq q{from_fn_adaptive};
            push @args, [ (0) x 33 ], [ (0) x 33 ];
            ok( lives { Math::RiceMath::Cheb->can( $name . $suffix )->(@args) },
                q{Given a nested call, then callback and detail storage stay separate}
            );
        }
    }
    return;
}

vectors();
errors();
open my $pod, q{<}, "$Bin/../lib/Math/RiceMath/Cheb.pm" or croak "POD: $!";
my $text = do { local $/ = undef; <$pod> };
close $pod or croak "POD: $!";
for my $name (@Math::RiceMath::Cheb::EXPORT_OK) {
    like( $text, qr/=item [^\n]*\b\Q$name\E\b/x, "Given export $name, then POD names it" );
}
done_testing;
1;
__DATA__
barycentric_weights_second	1	3ff0000000000000;barycentric_weights_first	1	3ff0000000000000
barycentric_eval	1	4008000000000000;barycentric_eval_first	1	4008000000000000
barycentric_derivative	1	0000000000000000;barycentric_derivative_first	1	0000000000000000
roots	1	3ff0000000000000,bfd0000000000000;series_extrema	1	bff0000000000000,4008000000000000,bff0000000000000,4008000000000000
values_to_coeffs	1	4008000000000000;coeffs_to_values	1	4008000000000000
values_first_to_coeffs	1	4008000000000000;coeffs_to_values_first	1	4008000000000000
from_fn_adaptive	1	3ff0000000000000,4008000000000000,0000000000000000,0000000000000000,0000000000000000,0000000000000000,0000000000000000,0000000000000000,0000000000000000,0000000000000000,0000000000000000,0000000000000000,0000000000000000,0000000000000000,0000000000000000,0000000000000000,0000000000000000,0000000000000000,0000000000000000,0000000000000000,0000000000000000,0000000000000000,0000000000000000,0000000000000000,0000000000000000,0000000000000000,0000000000000000,0000000000000000,0000000000000000,0000000000000000,0000000000000000,0000000000000000,0000000000000000,0000000000000000;from_fn	1	4008000000000000
series_quotient	1	3ff8000000000000;series_compose	1	4008000000000000
barycentric_weights_second	3	3fe0000000000000,bff0000000000000,3fe0000000000000;barycentric_weights_first	3	3fdfffffffffffff,bff0000000000000,3fdfffffffffffff
barycentric_eval	3	4003400000000000;barycentric_eval_first	3	4003cc24b2605eeb
barycentric_derivative	3	3ffc000000000000;barycentric_derivative_first	3	400085e81ed6d102
roots	3	4000000000000000,bfe6a09e667f3bcc,3fe6a09e667f3bcd,0000000000000000;series_extrema	3	bfc0000000000000,c009000000000000,3ff0000000000000,401c000000000000
values_to_coeffs	3	4002000000000000,3ff8000000000000,3fd0000000000000;coeffs_to_values	3	4008000000000000,c008000000000000,401c000000000000
values_first_to_coeffs	3	4002aaaaaaaaaaaa,3ffbb67ae8584caa,3fd555555555555a;coeffs_to_values_first	3	3ff4498517a7b354,c008000000000000,4012ed9eba16132a
from_fn_adaptive	3	4008000000000000,3fdfffffffffffff,bc96000000000000,3fe0000000000000,0000000000000000,0000000000000000,0000000000000000,0000000000000000,0000000000000000,0000000000000000,0000000000000000,0000000000000000,0000000000000000,0000000000000000,0000000000000000,0000000000000000,0000000000000000,0000000000000000,0000000000000000,0000000000000000,0000000000000000,0000000000000000,0000000000000000,0000000000000000,0000000000000000,0000000000000000,0000000000000000,0000000000000000,0000000000000000,0000000000000000,0000000000000000,0000000000000000,0000000000000000,0000000000000000;from_fn	3	3fe0000000000000,8000000000000000,3fe0000000000000
series_quotient	3	3fe0000000000000,3ff0000000000000,4000000000000000;series_compose	3	c000000000000000,3ff0000000000001,3ff0000000000000
barycentric_weights_second_f32	1	3f800000;barycentric_weights_first_f32	1	3f800000
barycentric_eval_f32	1	40400000;barycentric_eval_first_f32	1	40400000
barycentric_derivative_f32	1	00000000;barycentric_derivative_first_f32	1	00000000
roots_f32	1	3f800000,be800000;series_extrema_f32	1	bf800000,40400000,bf800000,40400000
values_to_coeffs_f32	1	40400000;coeffs_to_values_f32	1	40400000
values_first_to_coeffs_f32	1	40400000;coeffs_to_values_first_f32	1	40400000
from_fn_adaptive_f32	1	3f800000,40400000,00000000,00000000,00000000,00000000,00000000,00000000,00000000,00000000,00000000,00000000,00000000,00000000,00000000,00000000,00000000,00000000,00000000,00000000,00000000,00000000,00000000,00000000,00000000,00000000,00000000,00000000,00000000,00000000,00000000,00000000,00000000,00000000;from_fn_f32	1	40400000
series_quotient_f32	1	3fc00000;series_compose_f32	1	40400000
barycentric_weights_second_f32	3	3f000000,bf800000,3f000000;barycentric_weights_first_f32	3	3f000000,bf800000,3efffffa
barycentric_eval_f32	3	401a0000;barycentric_eval_first_f32	3	401e6125
barycentric_derivative_f32	3	3fe00001;barycentric_derivative_first_f32	3	40042f3f
roots_f32	3	40000000,bf3504f3,3f3504f3,00000000;series_extrema_f32	3	be000000,c0480000,3f800000,40e00000
values_to_coeffs_f32	3	40100000,3fc00001,3e800000;coeffs_to_values_f32	3	40400000,c0400000,40e00000
values_first_to_coeffs_f32	3	40155556,3fddb3db,3eaaaacb;coeffs_to_values_first_f32	3	3fa24c2c,c0400000,40976cf8
from_fn_adaptive_f32	3	40400000,3f000000,33800000,3f000001,00000000,00000000,00000000,00000000,00000000,00000000,00000000,00000000,00000000,00000000,00000000,00000000,00000000,00000000,00000000,00000000,00000000,00000000,00000000,00000000,00000000,00000000,00000000,00000000,00000000,00000000,00000000,00000000,00000000,00000000;from_fn_f32	3	3f000000,80000000,3f000000
series_quotient_f32	3	3f000000,3f7fffff,40000000;series_compose_f32	3	c0000000,3f7ffffe,3f800000
