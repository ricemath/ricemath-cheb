package Math::RiceMath::Cheb;

use strict;
use warnings;

use Exporter 'import';

our $VERSION   = '0.1.0';
our @EXPORT_OK = ();

1;

__END__

=head1 NAME

Math::RiceMath::Cheb - Chebyshev routines over the ricemath-cheb C library

=head1 SYNOPSIS

    use Math::RiceMath::Cheb ();
    print "version $Math::RiceMath::Cheb::VERSION\n";

=head1 DESCRIPTION

This module binds the C library of the ricemath-cheb crate with FFI::Platypus.
Later versions add the functions.

=head1 LICENSE

MIT OR Apache-2.0

=cut
