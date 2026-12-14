package main;
use strict;
use warnings;
use Carp qw(croak);
use Test2::V0;
use File::Find;
use version ();
use FindBin qw($Bin);

my $root = "$Bin/..";
my %on_disk;
find(
    {   no_chdir => 1,
        wanted   => sub {
            return if !-f $_;
            return if $_ =~ m{/(?:META\.(?:yml|json)|MYMETA\..*|Makefile|pm_to_blib)$}x;
            return if $_ =~ m{/blib/}x;
            ( my $rel = $_ ) =~ s{^\Q$root\E/}{}x;
            $on_disk{$rel} = 1;
        },
    },
    $root
);

open my $fh, '<', "$root/MANIFEST" or croak "MANIFEST: $!";
chomp( my @lines = <$fh> );
close $fh or croak "MANIFEST: $!";
my %listed = map { ( ( split /\s/x, $_ )[0] => 1 ) } grep {/\S/x} @lines;
delete @listed{qw(META.yml META.json)};

is( [ grep { !$listed{$_} } sort keys %on_disk ],  [], 'every file is in MANIFEST' );
is( [ grep { !-e "$root/$_" } sort keys %listed ], [], 'every MANIFEST line exists' );

my $cargo;
if ( -f "$root/../Cargo.toml" ) {
    open my $cg, '<', "$root/../Cargo.toml" or croak "Cargo.toml: $!";
    while (<$cg>) {
        if (/^version\s*=\s*"([^"]+)"/x) { $cargo = $1; last }
    }
    close $cg or croak "Cargo.toml: $!";
}

ok( lives { require Math::RiceMath::Cheb },             'Math::RiceMath::Cheb loads' );
ok( version::is_strict($Math::RiceMath::Cheb::VERSION), 'VERSION is strict' );
if ( defined $cargo ) {
    ( my $plain = $Math::RiceMath::Cheb::VERSION ) =~ s/\Av//x;
    is( $plain, $cargo, 'VERSION equals Cargo.toml' );
}

done_testing;

1;
