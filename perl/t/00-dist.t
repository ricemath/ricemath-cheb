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

# Repository only: the tarball has no .github folder, so skip there.
SKIP: {
    my $wf_path = "$root/../.github/workflows/cpan.yml";
    skip 'repository checkout required', 12 if !-e "$root/../.git";
    ok( -f $wf_path, 'Given the repository, then cpan.yml exists' );
    open my $wf, '<', $wf_path or croak "cpan.yml: $!";
    local $/ = undef;
    my $yml = <$wf>;
    close $wf or croak "cpan.yml: $!";
    like(
        $yml,
        qr/tags:\s*\[\s*"v\*",\s*"perl-v\*"\s*\]/x,
        'Given cpan.yml, then it triggers on v* and perl-v* tags'
    );
    like( $yml, qr/^\s*workflow_dispatch:/mx,
        'Given cpan.yml, then it triggers on workflow_dispatch' );
    like( $yml, qr/ricemath-cheb-capi/x, 'Given cpan.yml, then it builds ricemath-cheb-capi' );
    like( $yml, qr/make[ ]test/x,        'Given cpan.yml, then it tests the unpacked tarball' );
    like(
        $yml,
        qr{fastapi\.metacpan\.org/v1/release/Math-RiceMath-Cheb-}x,
        'Given cpan.yml, then it checks MetaCPAN for duplicates'
    );
    like( $yml, qr/environment:\s*cpan\b/x,
        'Given cpan.yml, then the publish job uses environment cpan' );

    # Split into short checks: one long regex fails perlcritic.
    my ($publish) = $yml =~ /^[ ]{2}publish:(.*)\z/smx;
    ok( defined $publish, 'Given cpan.yml, then it has a publish job' );
    like(
        $publish // q{},
        qr/^\s+if:\s*github\.event_name\s*==\s*'push'/mx,
        'Given publish job, then it runs only on push events'
    );
    like(
        $publish // q{},
        qr/startsWith\(github\.ref,\s*'refs\/tags\/v'\)/x,
        'Given publish job, then it runs only on v* tags'
    );
    like( $publish // q{}, qr/cpan-upload/x, 'Given publish job, then cpan-upload runs there' );
    my @uploads = $yml =~ /cpan-upload\s+-u/gx;
    is( scalar @uploads, 1, 'Given cpan.yml, then it has one cpan-upload command' );
}

done_testing;

1;
