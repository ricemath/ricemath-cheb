use strict;
use warnings;
use Test2::V0;
use File::Temp qw(tempdir);
use File::Spec;
use FindBin qw($Bin);
use lib "$Bin/../lib";
use Math::RiceMath::Cheb::FFI;

my $dir = tempdir( CLEANUP => 1 );
my ($mine) = Math::RiceMath::Cheb::FFI::library_names();
my $own    = File::Spec->catfile( $dir, $mine );
my $other  = File::Spec->catfile( $dir, q{libricemath_other_capi.so} );
for my $file ( $own, $other ) {
    open my $fh, q{>}, $file or die "write $file: $!";
    close $fh or die "close $file: $!";
}

sub fake {
    my (%arg) = @_;
    no warnings 'redefine';    ## no critic (TestingAndDebugging::ProhibitNoWarnings)
    no strict 'refs';          ## no critic (TestingAndDebugging::ProhibitNoStrict)
    delete ${'Alien::RiceMath::'}{library_for};
    *{'Alien::RiceMath::dynamic_libs'} = $arg{dies} ? sub { die "boom\n" } : sub { @{ $arg{libs} } };
    *{'Alien::RiceMath::library_for'} = $arg{for} if $arg{for};
    $INC{'Alien/RiceMath.pm'} = 1;
    return;
}
my @names = ($mine);

fake( libs => [ $other, $own ] );
is( Math::RiceMath::Cheb::FFI::alien_library( \@names ),
    $own, q{Given another library first, when the loader runs, then it returns this library} );

fake( libs => [$other] );
is( Math::RiceMath::Cheb::FFI::alien_library( \@names ),
    undef, q{Given only another library, when the loader runs, then it returns nothing} );

fake( libs => [$other], for => sub { $own } );
is( Math::RiceMath::Cheb::FFI::alien_library( \@names ),
    $own, q{Given library_for, when the loader runs, then it returns that file} );

fake( libs => [$other], for => sub { $other } );
is( Math::RiceMath::Cheb::FFI::alien_library( \@names ),
    undef, q{Given library_for names another module file, then it is refused} );

fake( dies => 1 );
is( Math::RiceMath::Cheb::FFI::alien_library( \@names ),
    undef, q{Given an Alien that dies, when the loader runs, then it goes on} );

open my $mk, q{<}, "$Bin/../Makefile.PL" or die "read Makefile.PL: $!";
my $text = do { local $/ = undef; <$mk> };
close $mk or die "close: $!";
like( $text, qr/PREREQ_PM\s*=>\s*\{[^}]*'Alien::RiceMath'/x,
    q{Given Makefile.PL, when read, then Alien::RiceMath is a runtime prerequisite} );
done_testing;
