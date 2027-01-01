package main;
use strict;
use warnings;
use Carp qw(croak);
use Test2::V0;
use FindBin              qw($Bin);
use Math::RiceMath::Cheb qw(
    values_to_coeffs_fast values_first_to_coeffs_fast coeffs_to_values_fast
    coeffs_to_values_first_fast amplitude_phase values_to_coeffs fast_work_len
);
use Math::RiceMath::Cheb::FFI;

my $have_lib = eval { Math::RiceMath::Cheb::FFI::find_library() };
plan( skip_all => 'ricemath-cheb-capi C library not found: set RICEMATH_CHEB_LIB' ) if !$have_lib;

my $path = "$Bin/../../tests/fixtures/coeffs.tsv";
plan( skip_all => 'repository fixtures not found' ) if !-e $path;
open my $fh, '<', $path or croak "$path: $!";
my @lines = grep { !/^\#/x } <$fh>;
close $fh or croak "$path: $!";
my @head = split /\t/x, shift @lines;
chomp $head[-1];
my $eps = 2**-52;

sub work_len {
    my ($n) = @_;
    my $l   = 2 * $n;
    my $p   = 1;
    $p *= 2 while $p < 2 * $l - 1;
    return 2 * $l + 4 * $p;
}

my ( $rows, $bad ) = ( 0, 0 );
for my $line (@lines) {
    chomp $line;
    my %r;
    @r{@head} = split /\t/x, $line;
    my @v      = split /,/x, $r{values};
    my @c      = split /,/x, $r{coeffs};
    my $n      = scalar @v;
    my $first  = $r{kind} eq 'first';
    my @got    = (0) x $n;
    my $length = fast_work_len($n);
    is( $length, work_len($n),
        'Given a replay length, when fast_work_len runs, then it gives the defined work count' );
    my @work = (0) x $length;
    ( $first ? \&values_first_to_coeffs_fast : \&values_to_coeffs_fast )->( \@v, \@got, \@work );
    my $tol = $r{k_vc} * $eps * sqrt($n) * ( $r{vscale} + 1 );
    for my $i ( 0 .. $n - 1 ) { $bad++ if abs( $got[$i] - $c[$i] ) > $tol; }
    my @back = (0) x $n;
    ( $first ? \&coeffs_to_values_first_fast : \&coeffs_to_values_fast )->( \@c, \@back, \@work );
    $tol = $r{k_cv} * $eps * sqrt($n) * ( $r{csum} + 1 );
    for my $i ( 0 .. $n - 1 ) { $bad++ if abs( $back[$i] - $v[$i] ) > $tol; }
    $rows++;
}
ok( $rows > 10, 'Given coeffs.tsv, then it has rows' );
is( $bad, 0,
    'Given coeffs.tsv, when the fast transforms run, then each number is within its bound' );

for my $n ( 0, 16_777_217 ) {
    my $error = dies { fast_work_len($n) };
    isa_ok( $error, 'Math::RiceMath::Cheb::Error' );
}
my $arity = dies { fast_work_len() };
like( $arity, qr/Wrong[ ]argument[ ]count/x, 'Given no length, then the call fails' );

my @out  = (0) x 3;
my @work = (0) x 76;
values_to_coeffs_fast( [ 1, 0, 1 ], \@out, \@work );
ok( abs( $out[0] - 0.5 ) < 1e-14 && abs( $out[1] ) < 1e-14 && abs( $out[2] - 0.5 ) < 1e-14,
    'Given 1, 0, 1, then the coefficients are 0.5, 0, 0.5' );

my $err = dies { values_to_coeffs_fast( [], [], [] ) };
ok( $err, 'Given an empty list, when transformed, then it dies' );
$err = dies { values_to_coeffs_fast( [ 1, 2, 3 ], [ 0, 0, 0 ], [ 0, 0 ] ) };
ok( $err, 'Given a short work list, then it dies' );

my @ap = (0) x 4;
amplitude_phase( 3, 0, 4, 0, \@ap );
is( $ap[0], 5, 'Given 3 and 4, then the amplitude is 5' );
ok( abs( $ap[2] - atan2( 4, 3 ) ) < 1e-14, 'Given 3 and 4, then the phase is atan2(4, 3)' );
$err = dies { amplitude_phase( 0.1, 1, 0.1, 1, [ 0, 0, 0, 0 ] ) };
ok( $err, 'Given noise above the amplitude, then it dies' );
$err = dies { amplitude_phase( 1, -1, 1, 0, [ 0, 0, 0, 0 ] ) };
ok( $err, 'Given a negative standard deviation, then it dies' );
done_testing;
1;
