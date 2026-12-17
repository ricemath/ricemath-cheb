package Math::RiceMath::Cheb::Error;
use strict;
use warnings;
use Carp   qw(croak);
use Symbol qw(qualify_to_ref);
use overload q{""} => sub { return $_[0]->{message} }, fallback => 1;
my @kinds = qw(Ok InvalidInput TooLarge LengthMismatch SliceTooShort EmptySlice
    NoConvergence NullPointer Panic UnknownError);

for my $kind ( @kinds, q{LibraryNotFound} ) {
    *{ qualify_to_ref( __PACKAGE__ . q{::} . $kind . q{::ISA} ) } = [__PACKAGE__];
}
for my $field (
    qw(status kind kind_name field reason position expected found index expected_value found_value message)
    )
{
    *{ qualify_to_ref( $field, __PACKAGE__ ) } = sub { return $_[0]->{$field} };
}

sub throw {
    my ( $class, %fields ) = @_;
    croak( bless \%fields, $class );
}

sub from_detail {
    my ( $class, $detail, $kind_name ) = @_;
    my $status = $detail->code;
    my %fields = (
        status    => $status,
        kind      => $status & 255,
        kind_name => $kind_name,
        field     => $detail->field,
        reason    => $detail->reason,
        position  => ( $status >> 8 ) - 1
    );
    for my $text (qw(field reason)) { $fields{$text} =~ s/\x00.*\z//sx; }
    my $bit = 1;
    for my $field (qw(expected found index expected_value found_value)) {
        $fields{$field} = $detail->$field if $detail->set & $bit;
        $bit *= 2;
    }
    $fields{message} = "$kind_name at $fields{field}: $fields{reason} (status $status)";
    return bless \%fields, $class . q{::} . $kinds[ $fields{kind} ];
}
1;
__END__
=head1 NAME

Math::RiceMath::Cheb::Error - Error objects from the C library

=head1 DESCRIPTION

Errors stringify to their message. Accessors are status, kind, kind_name,
field, reason, position, expected, found, index, expected_value and found_value.
An unset number field returns undef. Position is zero-based, or -1 if absent.
throw takes named fields and throws an object of the selected class.

Subclasses are InvalidInput, TooLarge, LengthMismatch, SliceTooShort,
EmptySlice, NoConvergence, NullPointer, Panic, UnknownError and LibraryNotFound.
Each subclass inherits from Math::RiceMath::Cheb::Error.

=head1 LICENSE

MIT OR Apache-2.0

=cut
