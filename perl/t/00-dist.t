use strict;
use warnings;
use Test2::V0;
use File::Find;
use FindBin qw($Bin);

my $root = "$Bin/..";
my %on_disk;
find(
    {   no_chdir => 1,
        wanted   => sub {
            return if !-f $_;
            ( my $rel = $_ ) =~ s{^\Q$root\E/}{};
            $on_disk{$rel} = 1;
        },
    },
    $root
);

open my $fh, '<', "$root/MANIFEST" or die "MANIFEST: $!";
my %listed = map { chomp; ( $_ => 1 ) } grep { /\S/ } <$fh>;
close $fh;

is( [ grep { !$listed{$_} } sort keys %on_disk ], [], 'every file is in MANIFEST' );
is( [ grep { !-e "$root/$_" } sort keys %listed ], [], 'every MANIFEST line exists' );

open my $cg, '<', "$root/../Cargo.toml" or die "Cargo.toml: $!";
my $cargo;
while (<$cg>) {
    if (/^version\s*=\s*"([^"]+)"/) { $cargo = $1; last }
}
close $cg;

ok( lives { require Math::RiceMath::Cheb }, 'Math::RiceMath::Cheb loads' );
is( $Math::RiceMath::Cheb::VERSION, $cargo, 'VERSION equals Cargo.toml' );

done_testing;
