package main;
use strict;
use warnings;
use Carp qw(croak);
use Test2::V0;
use Math::RiceMath::Cheb ();
use FindBin qw($Bin);

my @names = qw(barycentric_weights_second barycentric_weights_first barycentric_eval
    barycentric_eval_first barycentric_derivative barycentric_derivative_first roots
    series_extrema values_to_coeffs coeffs_to_values values_first_to_coeffs
    coeffs_to_values_first from_fn_adaptive from_fn series_quotient series_compose);
for my $name (@names) {
    for my $suffix ( q{}, q{_f32} ) {
        ok( Math::RiceMath::Cheb->can( $name . $suffix ), "Given the module, then $name$suffix exists" );
    }
}
# Expected bits in DATA come from one direct Rust core run, in both precisions.
while (<DATA>) {
    chomp;
    my ( $name, $n, $expected ) = split /\t/x;
    my $base = $name;
    $base =~ s/_f32$//x;
    my @args;
    my @out = (0) x $n;
    my @work = (0) x 33;
    my $values = $n == 1 ? [3] : [ 1, 2, 4 ];
    if ( $base =~ /weights/x ) { @args = ( \@out ); }
    elsif ( $base =~ /^barycentric_/x ) { @args = ( $values, 0.25 ); }
    elsif ( $base =~ /^(?:values|coeffs)_/x ) { @args = ( $values, \@out ); }
    elsif ( $base eq q{roots} ) {
        @args = ( [ -1, 1 ], $n == 1 ? [ 0.25, 1 ] : [ 0, 0, 1 ], \@out, \@work );
    }
    elsif ( $base eq q{series_extrema} ) { @args = ( [ -1, 1 ], $values, \@work ); }
    elsif ( $base eq q{series_quotient} ) { @args = ( $values, [2], \@out, \@work ); }
    elsif ( $base eq q{series_compose} ) { @args = ( $values, [ 0, 0.5 ], \@out, \@work ); }
    else {
        my $f = $n == 1 ? sub { return 3 } : sub { return $_[0] * $_[0] };
        @args = ( $f, [ -1, 1 ] );
        if ( $base eq q{from_fn_adaptive} ) { @out = (0) x 33; push @args, 0.001; }
        push @args, \@out, \@work;
    }
    my $result = Math::RiceMath::Cheb->can($name)->(@args);
    my @actual = $base eq q{series_extrema} ? @{$result}
        : $base =~ /^barycentric_(?:eval|derivative)/x ? ($result) : @out;
    unshift @actual, $result if $base eq q{roots} || $base eq q{from_fn_adaptive};
    my $format = $name =~ /_f32$/x ? q{f>} : q{d>};
    is( join( q{,}, map { unpack q{H*}, pack $format, $_ } @actual ), $expected,
        "Given valid input $n, when $name runs, then Rust bits match" );
}
for my $suffix ( q{}, q{_f32} ) {
    my @cases = (
        [ q{barycentric_eval}, [ [], 0 ], q{EmptySlice}, 261, q{values}, 0, undef, undef ],
        [ q{roots}, [ [ -1, 1 ], [0], [], [] ], q{InvalidInput}, 513, q{coeffs}, 1, undef, undef ],
        [ q{values_to_coeffs}, [ [1], [] ], q{LengthMismatch}, 515, q{coeffs}, 1, 1, 0 ],
        [ q{from_fn_adaptive}, [ sub { return 1 }, [ -1, 1 ], 0.001, [], [] ],
            q{SliceTooShort}, 1028, q{coeffs}, 3, 33, 0 ],
        [ q{from_fn}, [ sub { return 1 }, [ -1, 1 ], [0], [] ],
            q{SliceTooShort}, 1284, q{work}, 4, 1, 0 ],
    );
    for my $case (@cases) {
        my ( $name, $args, $class, $status, $field, $position, $expected, $found ) = @{$case};
        my $error = dies { Math::RiceMath::Cheb->can( $name . $suffix )->( @{$args} ) };
        isa_ok( $error, [ q{Math::RiceMath::Cheb::Error::} . $class ] );
        is( [ $error->status, $error->kind, $error->field, $error->position,
                $error->expected, $error->found ],
            [ $status, $status & 255, $field, $position, $expected, $found ],
            q{Given invalid input, when called, then C detail fields survive} );
        ok( length $error->reason, q{C reason survives} );
    }
    for my $name (qw(from_fn from_fn_adaptive)) {
        for my $exception ( "callback failed\n", bless( {}, q{CallbackFailure} ) ) {
            my @args = ( sub { die $exception }, [ -1, 1 ] );
            push @args, 0.001 if $name eq q{from_fn_adaptive};
            push @args, [ (0) x 33 ], [ (0) x 33 ];
            is( dies { Math::RiceMath::Cheb->can( $name . $suffix )->(@args) }, $exception,
                q{Given a dying callback, then the same exception returns} );
        }
        my @args = ( sub { return Math::RiceMath::Cheb::eval_series( [ 3, 1 ], $_[0] ) }, [ -1, 1 ] );
        push @args, 0.001 if $name eq q{from_fn_adaptive};
        push @args, [ (0) x 33 ], [ (0) x 33 ];
        ok( lives { Math::RiceMath::Cheb->can( $name . $suffix )->(@args) },
            q{Given a nested call, then callback and detail storage stay separate} );
    }
}
open my $pod, q{<}, "$Bin/../lib/Math/RiceMath/Cheb.pm" or croak "POD: $!";
my $text = do { local $/ = undef; <$pod> };
close $pod or croak "POD: $!";
for my $name (@Math::RiceMath::Cheb::EXPORT_OK) {
    like( $text, qr/=item [^\n]*\b\Q$name\E\b/x, "Given export $name, then POD names it" );
}
done_testing;
1;
__DATA__
