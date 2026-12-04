package main;
use strict;
use warnings;
use Carp qw(croak);
use Test2::V0;
use Cwd                  qw(abs_path);
use FindBin              qw($Bin);
use Math::RiceMath::Cheb ();

sub read_text {
    my ($path) = @_;
    open my $fh, '<', $path or croak "$path: $!";
    local $/ = undef;
    my $text = <$fh>;
    close $fh or croak "$path: $!";
    return $text;
}

my $doc    = read_text("$Bin/../../docs/perl.md");
my $script = read_text("$Bin/../examples/example.pl");
my ($code) = $doc =~ /```perl\n(.*?)```/sx;
is( $code, $script, 'Given the document, when read, then its Perl block equals the script' );
my $marker = '<!-- expected output of perl/examples/example.pl -->';
my ( $before, $after ) = split /\Q$marker\E/x, $doc, 2;
my ($expected) = ( $after // q{} ) =~ /\A\s*```text\n(.*?)```/sx;
ok( defined $expected, 'Given the document, then the marked output block exists' );
my $lib = abs_path("$Bin/../lib");
open my $child, '-|', $^X, "-I$lib", "$Bin/../examples/example.pl"
    or croak "example: $!";
my @actual  = <$child>;
my $success = close $child;
ok( $success, 'Given the example, when run, then it exits successfully' );
my @expected = split /(?<=\n)/x, $expected // q{};
is( scalar @actual, scalar @expected, 'Given the output, then the line count matches' );

for my $i ( 0 .. $#expected ) {
    is( $actual[$i], $expected[$i], 'Example output line ' . ( $i + 1 ) );
}
for my $name (@Math::RiceMath::Cheb::EXPORT_OK) {
    like( $doc, qr/`\Q$name\E`/x, "Given the API table, then it names $name" );
}
done_testing;
1;
