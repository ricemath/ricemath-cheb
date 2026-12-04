package main;
use strict;
use warnings;
use Carp qw(croak);
use Test2::V0;
use File::Find;
use FindBin qw($Bin);

my $root = "$Bin/..";
my %on_disk;
find(
    {   no_chdir => 1,
        wanted   => sub {
            return if !-f $_;
            ( my $rel = $_ ) =~ s{^\Q$root\E/}{}x;
            $on_disk{$rel} = 1;
        },
    },
    $root
);

open my $fh, '<', "$root/MANIFEST" or croak "MANIFEST: $!";
chomp( my @lines = <$fh> );
close $fh or croak "MANIFEST: $!";
my %listed = map { ( $_ => 1 ) } grep { /\S/x } @lines;

is( [ grep { !$listed{$_} } sort keys %on_disk ], [], 'every file is in MANIFEST' );
is( [ grep { !-e "$root/$_" } sort keys %listed ], [], 'every MANIFEST line exists' );

open my $cg, '<', "$root/../Cargo.toml" or croak "Cargo.toml: $!";
my $cargo;
while (<$cg>) {
    if (/^version\s*=\s*"([^"]+)"/x) { $cargo = $1; last }
}
close $cg or croak "Cargo.toml: $!";

ok( lives { require Math::RiceMath::Cheb }, 'Math::RiceMath::Cheb loads' );
is( $Math::RiceMath::Cheb::VERSION, $cargo, 'VERSION equals Cargo.toml' );

done_testing;

1;
