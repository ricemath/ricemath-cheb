package main;
use strict;
use warnings;
use Carp qw(croak);
use Test2::V0;
use Config;
use Cwd        qw(getcwd);
use File::Copy qw(copy);
use File::Find;
use File::Path qw(make_path);
use File::Spec;
use File::Temp qw(tempdir);
use FindBin    qw($Bin);

BEGIN {
    if ( !-e "$Bin/../../.git" ) {
        Test2::V0::plan( skip_all => 'repository checkout required' );
    }
}
use Archive::Tar;
use ExtUtils::Manifest qw(manicheck filecheck);

my $make       = $Config{make} || q{make};
my @candidates = map { File::Spec->catfile( $_, $make ) } File::Spec->path;
plan skip_all => 'make is missing' if !grep { -f $_ && -x _ } ( $make, @candidates );
alarm 50;
my $source = File::Spec->rel2abs("$Bin/..");
my $temp   = tempdir( CLEANUP => 1 );
my @files;
find(
    {   no_chdir => 1,
        wanted   => sub {
            return if !-f $_;
            ( my $rel = $_ ) =~ s{^\Q$source\E/}{}x;
            push @files, $rel;
        },
    },
    $source
);
for my $rel (@files) {
    my ( $volume, $dirs ) = File::Spec->splitpath($rel);
    make_path( File::Spec->catdir( $temp, $dirs ) );
    copy( "$source/$rel", "$temp/$rel" ) or croak "copy $rel: $!";
}
my $cwd = getcwd();
chdir $temp or croak "chdir: $!";
is( [ manicheck() ], [], 'Given the dist copy, then every manifest entry exists' );
is( [ filecheck() ], [], 'Given the dist copy, then every source file is listed' );
for my $command ( [ $^X, 'Makefile.PL' ], [ $make, 'distcheck' ], [ $make, 'dist' ] ) {
    open my $child, '-|', @{$command} or croak "run @{$command}: $!";
    my @output  = <$child>;
    my $success = close $child;
    ok( $success, "Given a temporary dist copy, when @{$command} runs, then it succeeds" );
    diag @output if !$success;
    unlike(
        join( q{}, @output ),
        qr/(?:Not\ in\ MANIFEST|No\ such\ file)/x,
        'The dist reports no missing or unlisted file'
    );
}
my @archives = glob 'Math-RiceMath-Cheb-v0.1.2.tar.gz';
is( scalar @archives, 1, 'Given make dist, then one tarball exists' );
if (@archives) {
    my $tar     = Archive::Tar->new( $archives[0], 1 );
    my @members = $tar->list_files;
    for my $rel ( sort @files ) {
        ok( scalar( grep {m{^[^/]+/\Q$rel\E$}x} @members ), "The tarball contains $rel" );
    }
}
chdir $cwd or croak "restore directory: $!";
alarm 0;
done_testing;
1;
