package main;
use strict;
use warnings;
use Carp qw(croak);
use Test2::V0;
use Cwd                  qw(abs_path);
use FindBin              qw($Bin);
BEGIN {
    if ( !-e "$Bin/../../.git" ) {
        Test2::V0::plan( skip_all => 'repository checkout required' );
    }
}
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

my $last_line = $#actual > $#expected ? $#actual : $#expected;
for my $i ( 0 .. $last_line ) {
    is( $actual[$i], $expected[$i], 'Example output line ' . ( $i + 1 ) );
}
my ($api) = $doc =~ /^[#]{2}\ Functions\n(.*?)^[#]{2}\ Errors\n/msx;
ok( defined $api, 'Given the document, then its Functions section exists' );
for my $name (@Math::RiceMath::Cheb::EXPORT_OK) {
    like(
        $api // q{},
        qr/^\|\ \[?`[^|\n]*\b\Q$name\E`[^|\n]*\|/mx,
        "Given the function index, then it names $name"
    );
}

# Each example block that a text block follows is run, and its output is compared.
# A block that starts with a package line is a program. Any other block is a piece.
my ( @programs, @pieces );
while ( $doc =~ /```perl\n((?:(?!```).)*)```\n\n```text\n((?:(?!```).)*)```/gsx ) {
    my ( $source, $want ) = ( $1, $2 );
    push @{ $source =~ /\Apackage\ main;/x ? \@programs : \@pieces }, [ $source, $want ];
}
ok( scalar @programs >= 1, 'Given the document, then it has a second complete program' );
ok( scalar @pieces >= 30,  'Given the document, then it has an example for each function' );

sub run_source {
    my ($source) = @_;
    open my $run, '-|', $^X, "-I$lib", '-e', $source or croak "run: $!";
    local $/ = undef;
    my $output = <$run>;
    close $run or croak 'The example program failed';
    return $output;
}

for my $program (@programs) {
    is( run_source( $program->[0] ),
        $program->[1], 'Given a program of the page, when run, then it prints the shown text' );
}
my $names  = join q{ },                  @Math::RiceMath::Cheb::EXPORT_OK;
my $joined = join "print qq{---\\n};\n", map {"{\n$_->[0]\n}\n"} @pieces;
my @got    = split /^---\n/mx,
    run_source("use strict;\nuse warnings;\nuse Math::RiceMath::Cheb qw($names);\n$joined");
is( scalar @got, scalar @pieces, 'Given the function examples, when run, then each prints once' );
for my $i ( 0 .. $#pieces ) {
    is( $got[$i], $pieces[$i][1],
        'Given function example ' . ( $i + 1 ) . ', when run, then it prints the shown text' );
}
done_testing;
1;
