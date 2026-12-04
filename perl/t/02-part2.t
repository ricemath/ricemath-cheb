package main;
use strict;
use warnings;
use Carp qw(croak);
use Test2::V0;
use Math::RiceMath::Cheb ();
use Math::RiceMath::Cheb::Error;
use FindBin qw($Bin);

# Expected bits below come from one direct run of the Rust core in both precisions.
my @cases = (
    [   q{series_add}, [ [ 1, 2, 3 ], [ 3, -2 ], [ 0, 0, 0 ] ],
        [2],           q{4010000000000000,0000000000000000,4008000000000000}
    ],
    [   q{series_multiply}, [ [ 1, 2, 3 ], [ 3, -2 ], [ 0, 0, 0, 0 ] ],
        [2],                q{3ff0000000000000,3ff0000000000000,401c000000000000,c008000000000000}
    ],
    [   q{series_multiply_x}, [ [ 1, 2, 3 ], [ 0, 0, 0, 0 ] ],
        [1],                  q{3ff0000000000000,4004000000000000,3ff0000000000000,3ff8000000000000}
    ],
    [   q{series_from_monomial}, [ [ 1, 2, 3 ], [ 0, 0, 0 ] ],
        [1],                     q{4004000000000000,4000000000000000,3ff8000000000000}
    ],
    [   q{series_to_monomial},
        [ [ 1, 2, 3 ], [ 0, 0, 0 ], [ 0, 0, 0, 0, 0, 0 ] ],
        [ 1, 2 ],
        q{c000000000000000,4000000000000000,4018000000000000,0000000000000000,c008000000000000,0000000000000000,bff0000000000000,0000000000000000,4000000000000000}
    ],
    [   q{derivative}, [ [ -2, 4 ], [ 1, 2, 3 ], [ 0, 0, 0 ] ],
        [2],           q{3fe5555555555555,4010000000000000,0000000000000000}
    ],
    [   q{integral}, [ [ -2, 4 ], [ 1, 2, 3 ], [ 0, 0, 0, 0 ] ],
        [2],         q{bff8000000000000,bff8000000000000,3ff8000000000000,3ff8000000000000}
    ],
    [ q{definite_integral}, [ [ -2, 4 ], [ 1, 2, 3 ] ], [], q{0000000000000000} ],
    [ q{derivative_at},     [ [ -2, 4 ], [ 1, 2, 3 ], 0.25 ], [], q{bfd5555555555555} ],
    [   q{derivative_n}, [ [ -2, 4 ], [ 1, 2, 3 ], 0, [ 0, 0, 0 ] ],
        [3],             q{3ff0000000000000,4000000000000000,4008000000000000}
    ],
    [ q{integral_between}, [ [ -2, 4 ], [ 1, 2, 3 ], 1.5, -0.5 ], [], q{400f1c71c71c71c7} ],
    [   q{clenshaw_curtis_weights}, [ [ 0, 0, 0 ] ],
        [0],                        q{3fd5555555555556,3ff5555555555555,3fd5555555555556}
    ],
    [   q{fejer_weights}, [ [ 0, 0, 0 ] ],
        [0],              q{3fdc71c71c71c71c,3ff1c71c71c71c71,3fdc71c71c71c71c}
    ],
    [ q{eval_series},    [ [ 1,  2, 3 ], -0.5 ], [], q{bff8000000000000} ],
    [ q{eval_series_on}, [ [ -2, 4 ], [ 1, 2, 3 ], 0.25 ], [], q{c001000000000000} ],
    [   q{hessenberg_eigenvalues}, [ [2], 1, [0], [0] ],
        [ 0, 2, 3 ],               q{3ff0000000000000,4000000000000000,0000000000000000}
    ],
    [   q{chebyshev_points_first}, [ [ 0, 0, 0 ] ],
        [0],                       q{bfebb67ae8584caa,0000000000000000,3febb67ae8584caa}
    ],
    [   q{chebyshev_points_second}, [ [ 0, 0, 0 ] ],
        [0],                        q{bff0000000000000,0000000000000000,3ff0000000000000}
    ],
    [   q{series_add}, [ [ 0.25, -1, 0.5, 2 ], [ 3, -2 ], [ 0, 0, 0, 0 ] ],
        [2],           q{400a000000000000,c008000000000000,3fe0000000000000,4000000000000000}
    ],
    [   q{series_multiply}, [ [ 0.25, -1, 0.5, 2 ], [ 3, -2 ], [ 0, 0, 0, 0, 0 ] ],
        [2],
        q{3ffc000000000000,c010000000000000,3fe0000000000000,4016000000000000,c000000000000000}
    ],
    [   q{series_multiply_x}, [ [ 0.25, -1, 0.5, 2 ], [ 0, 0, 0, 0, 0 ] ],
        [1],
        q{bfe0000000000000,3fe0000000000000,3fe0000000000000,3fd0000000000000,3ff0000000000000}
    ],
    [   q{series_from_monomial}, [ [ 0.25, -1, 0.5, 2 ], [ 0, 0, 0, 0 ] ],
        [1], q{3fe0000000000000,3fe0000000000000,3fd0000000000000,3fe0000000000000}
    ],
    [   q{series_to_monomial},
        [ [ 0.25, -1, 0.5, 2 ], [ 0, 0, 0, 0 ], [ 0, 0, 0, 0, 0, 0, 0, 0 ] ],
        [ 1, 2 ],
        q{bfd0000000000000,c01c000000000000,3ff0000000000000,4020000000000000,0000000000000000,c008000000000000,0000000000000000,4010000000000000,3ff0000000000000,0000000000000000,c020000000000000,0000000000000000}
    ],
    [   q{derivative}, [ [ 0, 2 ], [ 0.25, -1, 0.5, 2 ], [ 0, 0, 0, 0 ] ],
        [2],           q{4014000000000000,4000000000000000,4028000000000000,0000000000000000}
    ],
    [   q{integral}, [ [ 0, 2 ], [ 0.25, -1, 0.5, 2 ], [ 0, 0, 0, 0, 0 ] ],
        [2],
        q{3fe2aaaaaaaaaaab,0000000000000000,bfe8000000000000,3fb5555555555555,3fd0000000000000}
    ],
    [ q{definite_integral}, [ [ 0, 2 ], [ 0.25, -1, 0.5, 2 ] ], [], q{3fc5555555555556} ],
    [ q{derivative_at},     [ [ 0, 2 ], [ 0.25, -1, 0.5, 2 ], 0.25 ], [], q{4014000000000000} ],
    [   q{derivative_n}, [ [ 0, 2 ], [ 0.25, -1, 0.5, 2 ], 1, [ 0, 0, 0, 0 ] ],
        [3],             q{4014000000000000,4000000000000000,4028000000000000,0000000000000000}
    ],
    [ q{integral_between}, [ [ 0, 2 ], [ 0.25, -1, 0.5, 2 ], 1.5, -0.5 ], [], q{4002aaaaaaaaaaaa} ],
    [   q{clenshaw_curtis_weights}, [ [ 0, 0, 0, 0 ] ],
        [0], q{3fbc71c71c71c71d,3fec71c71c71c71b,3fec71c71c71c71b,3fbc71c71c71c71d}
    ],
    [   q{fejer_weights}, [ [ 0, 0, 0, 0 ] ],
        [0],              q{3fd0ea41110082cd,3fe78adf777fbe99,3fe78adf777fbe99,3fd0ea41110082cd}
    ],
    [ q{eval_series},    [ [ 0.25, -1, 0.5, 2 ], 0.25 ], [], q{bffd000000000000} ],
    [ q{eval_series_on}, [ [ 0,    2 ], [ 0.25, -1, 0.5, 2 ], 0.25 ], [], q{4001800000000000} ],
    [   q{hessenberg_eigenvalues},
        [ [ 0, -1, 1, 0 ], 2, [ 0, 0 ], [ 0, 0 ] ],
        [ 0, 2, 3 ],
        q{0000000000000000,bff0000000000000,3ff0000000000000,0000000000000000,0000000000000000,0000000000000000,bff0000000000000,3ff0000000000000}
    ],
    [   q{chebyshev_points_first}, [ [ 0, 0, 0, 0 ] ],
        [0], q{bfed906bcf328d46,bfd87de2a6aea963,3fd87de2a6aea963,3fed906bcf328d46}
    ],
    [   q{chebyshev_points_second}, [ [ 0, 0, 0, 0 ] ],
        [0], q{bff0000000000000,bfdfffffffffffff,3fdfffffffffffff,3ff0000000000000}
    ],
    [   q{series_add_f32}, [ [ 1, 2, 3 ], [ 3, -2 ], [ 0, 0, 0 ] ],
        [2],               q{40800000,00000000,40400000}
    ],
    [   q{series_multiply_f32}, [ [ 1, 2, 3 ], [ 3, -2 ], [ 0, 0, 0, 0 ] ],
        [2],                    q{3f800000,3f800000,40e00000,c0400000}
    ],
    [   q{series_multiply_x_f32}, [ [ 1, 2, 3 ], [ 0, 0, 0, 0 ] ],
        [1],                      q{3f800000,40200000,3f800000,3fc00000}
    ],
    [   q{series_from_monomial_f32}, [ [ 1, 2, 3 ], [ 0, 0, 0 ] ],
        [1],                         q{40200000,40000000,3fc00000}
    ],
    [   q{series_to_monomial_f32},
        [ [ 1, 2, 3 ], [ 0, 0, 0 ], [ 0, 0, 0, 0, 0, 0 ] ],
        [ 1, 2 ],
        q{c0000000,40000000,40c00000,00000000,c0400000,00000000,bf800000,00000000,40000000}
    ],
    [   q{derivative_f32}, [ [ -2, 4 ], [ 1, 2, 3 ], [ 0, 0, 0 ] ],
        [2],               q{3f2aaaab,40800000,00000000}
    ],
    [   q{integral_f32}, [ [ -2, 4 ], [ 1, 2, 3 ], [ 0, 0, 0, 0 ] ],
        [2],             q{bfc00000,bfc00000,3fc00000,3fc00000}
    ],
    [ q{definite_integral_f32}, [ [ -2, 4 ], [ 1, 2, 3 ] ], [], q{00000000} ],
    [ q{derivative_at_f32},     [ [ -2, 4 ], [ 1, 2, 3 ], 0.25 ], [], q{beaaaaab} ],
    [   q{derivative_n_f32}, [ [ -2, 4 ], [ 1, 2, 3 ], 0, [ 0, 0, 0 ] ],
        [3],                 q{3f800000,40000000,40400000}
    ],
    [ q{integral_between_f32},        [ [ -2, 4 ], [ 1, 2, 3 ], 1.5, -0.5 ], [], q{4078e38f} ],
    [ q{clenshaw_curtis_weights_f32}, [ [ 0, 0, 0 ] ],       [0], q{3eaaaaaa,3faaaaab,3eaaaaaa} ],
    [ q{fejer_weights_f32},           [ [ 0, 0, 0 ] ],       [0], q{3ee38e39,3f8e38e4,3ee38e39} ],
    [ q{eval_series_f32},             [ [ 1, 2, 3 ], -0.5 ], [],  q{bfc00000} ],
    [ q{eval_series_on_f32},          [ [ -2, 4 ], [ 1, 2, 3 ], 0.25 ], [], q{c0080000} ],
    [   q{hessenberg_eigenvalues_f32}, [ [2], 1, [0], [0] ],
        [ 0, 2, 3 ],                   q{3f800000,40000000,00000000}
    ],
    [ q{chebyshev_points_first_f32},  [ [ 0, 0, 0 ] ], [0], q{bf5db3d8,00000000,3f5db3d8} ],
    [ q{chebyshev_points_second_f32}, [ [ 0, 0, 0 ] ], [0], q{bf800000,00000000,3f800000} ],
    [   q{series_add_f32}, [ [ 0.25, -1, 0.5, 2 ], [ 3, -2 ], [ 0, 0, 0, 0 ] ],
        [2],               q{40500000,c0400000,3f000000,40000000}
    ],
    [   q{series_multiply_f32}, [ [ 0.25, -1, 0.5, 2 ], [ 3, -2 ], [ 0, 0, 0, 0, 0 ] ],
        [2],                    q{3fe00000,c0800000,3f000000,40b00000,c0000000}
    ],
    [   q{series_multiply_x_f32}, [ [ 0.25, -1, 0.5, 2 ], [ 0, 0, 0, 0, 0 ] ],
        [1],                      q{bf000000,3f000000,3f000000,3e800000,3f800000}
    ],
    [   q{series_from_monomial_f32}, [ [ 0.25, -1, 0.5, 2 ], [ 0, 0, 0, 0 ] ],
        [1],                         q{3f000000,3f000000,3e800000,3f000000}
    ],
    [   q{series_to_monomial_f32},
        [ [ 0.25, -1, 0.5, 2 ], [ 0, 0, 0, 0 ], [ 0, 0, 0, 0, 0, 0, 0, 0 ] ],
        [ 1, 2 ],
        q{be800000,c0e00000,3f800000,41000000,00000000,c0400000,00000000,40800000,3f800000,00000000,c1000000,00000000}
    ],
    [   q{derivative_f32}, [ [ 0, 2 ], [ 0.25, -1, 0.5, 2 ], [ 0, 0, 0, 0 ] ],
        [2],               q{40a00000,40000000,41400000,00000000}
    ],
    [   q{integral_f32}, [ [ 0, 2 ], [ 0.25, -1, 0.5, 2 ], [ 0, 0, 0, 0, 0 ] ],
        [2],             q{3f155555,00000000,bf400000,3daaaaab,3e800000}
    ],
    [ q{definite_integral_f32}, [ [ 0, 2 ], [ 0.25, -1, 0.5, 2 ] ], [], q{3e2aaaaa} ],
    [ q{derivative_at_f32},     [ [ 0, 2 ], [ 0.25, -1, 0.5, 2 ], 0.25 ], [], q{40a00000} ],
    [   q{derivative_n_f32}, [ [ 0, 2 ], [ 0.25, -1, 0.5, 2 ], 1, [ 0, 0, 0, 0 ] ],
        [3],                 q{40a00000,40000000,41400000,00000000}
    ],
    [ q{integral_between_f32}, [ [ 0, 2 ], [ 0.25, -1, 0.5, 2 ], 1.5, -0.5 ], [], q{40155556} ],
    [   q{clenshaw_curtis_weights_f32}, [ [ 0, 0, 0, 0 ] ],
        [0],                            q{3de38e38,3f638e39,3f638e39,3de38e38}
    ],
    [ q{fejer_weights_f32},  [ [ 0, 0, 0, 0 ] ], [0], q{3e875208,3f3c56fc,3f3c56fc,3e875208} ],
    [ q{eval_series_f32},    [ [ 0.25, -1, 0.5, 2 ], 0.25 ],           [], q{bfe80000} ],
    [ q{eval_series_on_f32}, [ [ 0, 2 ], [ 0.25, -1, 0.5, 2 ], 0.25 ], [], q{400c0000} ],
    [   q{hessenberg_eigenvalues_f32},
        [ [ 0, -1, 1, 0 ], 2, [ 0, 0 ], [ 0, 0 ] ],
        [ 0, 2, 3 ],
        q{00000000,bf800000,3f800000,00000000,00000000,00000000,bf800000,3f800000}
    ],
    [   q{chebyshev_points_first_f32}, [ [ 0, 0, 0, 0 ] ],
        [0],                           q{bf6c835e,bec3ef16,3ec3ef16,3f6c835e}
    ],
    [   q{chebyshev_points_second_f32}, [ [ 0, 0, 0, 0 ] ],
        [0],                            q{bf800000,bf000000,3f000000,3f800000}
    ],
);
for my $case (@cases) {
    my ( $name, $args, $outputs, $expected ) = @{$case};
    my $result = Math::RiceMath::Cheb->can($name)->( @{$args} );
    my @values = @{$outputs}       ? map { @{ $args->[$_] } } @{$outputs} : ($result);
    my $format = $name =~ /_f32$/x ? q{f>}                                : q{d>};
    my $bits   = join q{,}, map { unpack q{H*}, pack $format, $_ } @values;
    is( $bits, $expected, "Given valid inputs, when $name runs, then Rust bits match" );
}
for my $suffix ( q{}, q{_f32} ) {
    my @errors = (
        [ q{series_add},  [ [], [1], [0] ],              q{EmptySlice},     261, q{a},      0 ],
        [ q{derivative},  [ [ -1, 1 ], [ 1, 2 ], [0] ],  q{LengthMismatch}, 771, q{out},    2 ],
        [ q{eval_series}, [ [], 0 ],                     q{EmptySlice},     261, q{coeffs}, 0 ],
        [ q{hessenberg_eigenvalues}, [ [1], 0, [], [] ], q{InvalidInput},   513, q{n},      1 ],
        [ q{chebyshev_points_first}, [ [] ],             q{EmptySlice},     261, q{out},    0 ],
    );
    for my $case (@errors) {
        my ( $name, $args, $class, $status, $field, $position ) = @{$case};
        my $error = dies { Math::RiceMath::Cheb->can( $name . $suffix )->( @{$args} ) };
        isa_ok( $error,
            [ q{Math::RiceMath::Cheb::Error::} . $class, q{Math::RiceMath::Cheb::Error} ] );
        is( [ $error->status, $error->kind,  $error->field, $error->position ],
            [ $status,        $status & 255, $field,        $position ],
            q{Given invalid input, then C detail fields survive}
        );
        like( "$error", qr/\Q$field\E/x, q{error string has field} );
        if ( $class eq q{LengthMismatch} ) {
            is( [ $error->expected, $error->found ], [ 2, 1 ], q{set bits expose size fields} );
        }
        else { is( $error->expected, undef, q{unset size is absent} ); }
    }
}
open my $pod, q{<}, "$Bin/../lib/Math/RiceMath/Cheb.pm" or croak "POD: $!";
my $text = do { local $/ = undef; <$pod> };
close $pod;
for my $name (@Math::RiceMath::Cheb::EXPORT_OK) {
    like( $text, qr/=item [^\n]*\b\Q$name\E\b/x, "Given export $name, then POD names it" );
}
is( scalar @Math::RiceMath::Cheb::EXPORT_OK, 36, q{all 18 pairs are exported} );
done_testing;
1;
