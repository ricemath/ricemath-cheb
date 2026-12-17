package main;
use strict;
use warnings;
use Test2::V0;
use FindBin qw($Bin);
use lib "$Bin/lib";
use Replay;

plan( skip_all => 'repository checkout or RICEMATH_CHEB_RESULTS required' )
    if !-e "$Bin/../../.git" && !defined $ENV{RICEMATH_CHEB_RESULTS};
{
    local $ENV{RICEMATH_CHEB_RESULTS} = undef;
    like( dies { Replay::read_rows() },
        qr/RICEMATH_CHEB_RESULTS/x,
        q{Given no results variable, when read, then the error names it} );
}
my ( $rows, $end ) = Replay::read_rows();
is( scalar @{$rows}, $end, q{Given the file, when counted, then R count equals END} );
my ( %coverage, %counts, @differences );
my $failed  = 0;
my %bound   = map { $_ => 1 } Replay::function_names();
my $unbound = 0;
for my $row ( @{$rows} ) {
    if ( !exists $bound{ $row->{name} } ) { ++$unbound; next; }
    $coverage{ $row->{kind} }{ $row->{name} } = 1;
    ++$counts{ $row->{kind} };
    my $difference = Replay::compare_row($row);
    if ( defined $difference ) {
        ++$failed;
        push @differences, "$row->{kind} $row->{name} $row->{case}: $difference"
            if @differences < 10;
    }
}
note($_) for @differences;
note("Native records without Perl bindings: $unbound");
note("Replay: $end lines; f64 $counts{f64}; f32 $counts{f32}; $failed differences");
is( $failed, 0, q{Given Rust rows, when Perl replays, then status, bits and detail field match} );
for my $kind (qw(f64 f32)) {
    is( [ sort keys %{ $coverage{$kind} } ],
        [ sort( Replay::function_names() ) ],
        "Given the file, when checked, then every $kind function has a line"
    );
}
done_testing;
1;
