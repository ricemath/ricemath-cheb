package main;
use strict;
use warnings;
use Carp qw(croak);
use Test2::V0;
use FindBin              qw($Bin);
use Math::RiceMath::Cheb qw(minimax minimax_weighted minimax_work_len minimax_f32);
use Math::RiceMath::Cheb::FFI;

my $have_lib = eval { Math::RiceMath::Cheb::FFI::find_library() };
plan( skip_all => 'ricemath-cheb-capi C library not found' ) if !$have_lib;

my %bound = ( 'pi' => 4 * atan2( 1, 1 ), 'pi/2' => 2 * atan2( 1, 1 ) );
sub bound { my ($text) = @_; return exists $bound{$text} ? $bound{$text} : 0 + $text }

# Reference data of tests/data/remez.tsv, read in place.
my $path = "$Bin/../../tests/data/remez.tsv";
plan( skip_all => 'repository checkout required' ) if !-r $path;
open my $fh, '<', $path or croak "cannot open $path";
my @lines = <$fh>;
close $fh or croak "cannot close $path";
my $rows = 0;
for my $line (@lines) {
    chomp $line;
    next if $line =~ /^\#/x;
    my ( $kind, $lo, $hi, $n, $e, $co ) = split /\t/x, $line;
    ( $lo, $hi ) = ( bound($lo), bound($hi) );
    my @want = grep {length} split /,/x, $co // q{};
    my @c    = (0) x ( $n + 1 );
    my @w    = (0) x minimax_work_len($n);
    my $p    = $n + 1;
    my $r;

    if ( $kind eq 'exp_rel' ) {
        $r = minimax_weighted(
            sub { exp $_[0] },
            sub { exp( -$_[0] ) },
            [ $lo, $hi ],
            1e-8, 60, \@c, \@w
        );
    }
    else {
        my %fn = (
            exp      => sub { exp $_[0] },
            sin      => sub { sin $_[0] },
            abs      => sub { abs $_[0] },
            monomial => sub { $_[0]**$p },
        );
        $r = minimax( $fn{$kind}, [ $lo, $hi ], 1e-8, 60, \@c, \@w );
    }
    my $slack = 1e-8 * $e + 5e-14;
    ok( $r->{levelled_error} <= $e + $slack && $r->{max_error} >= $e - $slack, "bounds $line" );
    ok( abs( $r->{levelled_error} - $e ) <= 2e-8 * $e + 5e-14,                 "levelled $line" );
    for my $k ( 0 .. $#want ) {
        ok( abs( $c[$k] - $want[$k] ) <= 1e-7 * $e + 5e-14, "c[$k] $line" );
    }
    $rows++;
}
is( $rows, 29, 'all rows' );

my $e = dies { minimax_work_len(51) };
isa_ok( $e, ['Math::RiceMath::Cheb::Error::TooLarge'], 'degree above 50' );
$e = dies {
    minimax( sub { return 9**9**9 / 9**9**9 }, [ -1, 1 ], 1e-8, 60, [ (0) x 3 ], [ (0) x 30 ] )
};
isa_ok( $e, ['Math::RiceMath::Cheb::Error::InvalidInput'], 'nan from f' );
$e = dies {
    minimax( sub { die "boom\n" }, [ -1, 1 ], 1e-8, 60, [ (0) x 3 ], [ (0) x 30 ] )
};
is( $e, "boom\n", 'callback exception is rethrown' );
my @c = (0) x 5;
my $r = minimax_f32( sub { exp $_[0] }, [ -1, 1 ], 1e-3, 60, \@c, [ (0) x minimax_work_len(4) ] );
ok( $r->{max_error} < 1e-3, 'f32 runs' );
done_testing;
1;
