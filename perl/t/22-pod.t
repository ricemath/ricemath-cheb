package main;
use strict;
use warnings;
use Carp qw(croak);
use Test2::V0;
use Cwd qw(abs_path);
use File::Find;
use FindBin qw($Bin);
use Pod::Checker;
use Math::RiceMath::Cheb ();

alarm 50;
my $root = "$Bin/..";
my $lib  = abs_path("$root/lib");

sub read_text {
    my ($path) = @_;
    open my $fh, '<', $path or croak "$path: $!";
    local $/ = undef;
    my $text = <$fh>;
    close $fh or croak "$path: $!";
    return $text;
}

my @modules;
find(
    {   no_chdir => 1,
        wanted   => sub { push @modules, $File::Find::name if -f $_ && /[.]pm\z/x; },
    },
    $lib
);
ok( scalar @modules, 'Given lib, when searched, then modules exist' );
for my $path ( sort @modules ) {
    my $messages = q{};
    open my $sink, '>', \$messages or croak "POD output: $!";
    my $checker = Pod::Checker->new( -warnings => 2 );
    $checker->parse_from_file( $path, $sink );
    close $sink or croak "POD output: $!";
    is( $checker->num_errors,   0, "Given $path, when checked, then POD has no errors" );
    is( $checker->num_warnings, 0, "Given $path, when checked, then POD has no warnings" );
    diag $messages if $checker->num_errors || $checker->num_warnings;
}

my $source = read_text("$lib/Math/RiceMath/Cheb.pm");
my ($pod) = $source =~ /^__END__\s*\n(.*)\z/msx;
$pod //= q{};
my @required = (
    qw(NAME VERSION SYNOPSIS DESCRIPTION INSTALLATION EXPORTS FUNCTIONS ERRORS),
    'NUMBER TYPES AND ACCURACY',
    'SEE ALSO', 'SUPPORT', 'AUTHOR', 'COPYRIGHT AND LICENSE'
);
my @headings = $pod =~ /^=head1[ ]+([^\n]+)$/gmx;
is( \@headings, \@required, 'Given the main POD, then all 13 sections exist in order' );
like( $pod, qr{https://justanyone[.]com}x, 'Given the POD, then it names justanyone.com' );

my %sections;
while ( $pod =~ /^=head2[ ]+(\w+)\s*\n(.*?)(?=^=head[12]\b|^=cut\b|\z)/gmsx ) {
    $sections{$1} = $2;
}
for my $name (@Math::RiceMath::Cheb::EXPORT_OK) {
    like( $sections{$name} // q{},
        qr/\S/x, "Given export $name, then it has a nonempty head2 section" );
}

my ($synopsis) = $pod =~ /^=head1[ ]SYNOPSIS\s*\n(.*?)(?=^=head1)/msx;
my @code_lines = ( $synopsis // q{} ) =~ /^([ \t]+\S[^\n]*|[ \t]+)$/gmx;
my $code       = join "\n", @code_lines;
like( $code, qr/use[ ]strict;/x,   'Given SYNOPSIS, then strict is enabled' );
like( $code, qr/use[ ]warnings;/x, 'Given SYNOPSIS, then warnings are enabled' );
like( $code, qr/use[ ]Math::RiceMath::Cheb[ ]qw\(/x,
    'Given SYNOPSIS, then functions are imported' );
unlike(
    $code,
    qr/\$ (?: Math::RiceMath::Cheb:: )? VERSION\b/x,
    'Given SYNOPSIS, then it does more than print VERSION'
);

SKIP: {
    my $found   = eval { Math::RiceMath::Cheb::FFI::find_library() };
    my $error   = $@;
    my $missing = ref $error && $error->isa('Math::RiceMath::Cheb::Error::LibraryNotFound');
    skip 'No native library on this machine', 2
        if !$found && $missing && !$ENV{RICEMATH_CHEB_LIB};
    open my $child, '-|', $^X, "-I$lib", '-e', $code or croak "SYNOPSIS: $!";
    my $output  = do { local $/ = undef; <$child> };
    my $success = close $child;
    ok( $success, 'Given SYNOPSIS and the library, when run, then it exits zero' );
    like( $output // q{}, qr/\S/x, 'Given SYNOPSIS, when run, then it prints results' );
}

my $changes = read_text("$root/Changes");
( my $version = $Math::RiceMath::Cheb::VERSION ) =~ s/\Av//x;
like(
    $changes,
    qr/(?<![\d.])v?\Q$version\E(?![\d.])/x,
    'Given Changes, then it names the current version'
);
alarm 0;
done_testing;
1;
