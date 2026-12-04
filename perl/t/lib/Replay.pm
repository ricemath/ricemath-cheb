package Replay;
use strict;
use warnings;
use Carp           qw(croak);
use File::Basename qw(dirname);
use File::Spec;
use File::Glob   qw(bsd_glob);
use Scalar::Util qw(blessed);
use FFI::Platypus 2.00;
use Math::RiceMath::Cheb ();

# Each entry holds the public sub and the integer positions in an R argument list.
my %functions = (
    chebyshev_points_first     => [0],
    chebyshev_points_second    => [0],
    eval_series                => [],
    eval_series_on             => [],
    values_to_coeffs           => [],
    coeffs_to_values           => [],
    values_first_to_coeffs     => [],
    coeffs_to_values_first     => [],
    barycentric_weights_first  => [0],
    barycentric_weights_second => [0],
    barycentric_eval           => [],
    barycentric_eval_first     => [],
    derivative                 => [],
    integral                   => [],
    definite_integral          => [],
    series_add                 => [0],
    series_multiply            => [ 0, 1 ],
    hessenberg_eigenvalues     => [0],
    roots                      => [],
    from_fn                    => [2],
    from_fn_adaptive           => [ 3, 4 ],
    series_multiply_x          => [],
    series_from_monomial       => [],
);
for my $name ( keys %functions ) {
    $functions{$name} = [ Math::RiceMath::Cheb->can($name), $functions{$name} ];
}

sub function_names { return keys %functions; }

# These native records have no Perl binding yet.
my %unbound = map { $_ => 1 } qw(
    series_to_monomial derivative_at derivative_n integral_between
    clenshaw_curtis_weights fejer_weights barycentric_derivative
    barycentric_derivative_first series_extrema series_quotient series_compose
);

sub number {
    my ($hex) = @_;
    croak "invalid f64 bits: $hex" if $hex !~ /\A[0-9a-f]{16}\z/x;

    # Split the integer to avoid Perl's nonportable large hex literal warning.
    my $bits = ( hex substr $hex, 0, 8 ) << 32 | hex substr $hex, 8, 8;
    return unpack q{d<}, pack q{Q<}, $bits;
}

sub bits {
    my ( $value, $kind ) = @_;
    if ( $kind eq q{f32} ) {
        my $single = unpack q{L<}, pack q{f<}, $value;
        $value = unpack q{f<}, pack q{L<}, $single;
    }
    return sprintf q{%016x}, unpack q{Q<}, pack q{d<}, $value;
}

sub decode_line {
    my ($line) = @_;
    my @fields = split /\t/x, $line, -1;
    croak q{record field count} if @fields != 9;
    my ( $tag, $kind, $name, $case, $callback, $encoded, $status, $results, $field ) = @fields;
    croak q{invalid R record}
        if $tag ne q{R}
        || $kind !~ /\Af(?:32|64)\z/x
        || ( !exists $functions{$name} && !exists $unbound{$name} )
        || $status !~ /\A[0-9]+\z/x;
    my @args = map { number($_) } split /,/x, $encoded;
    for my $position ( @{ exists $functions{$name} ? $functions{$name}[1] : [] } ) {
        my $value = $args[$position];
        croak "invalid integer argument: $name"
            if !defined $value
            || $value < 0
            || $value > 16_777_216
            || $value != int $value;
        $args[$position] = int $value;
    }
    if ( $status == 0 ) {
        number($_) for split /,/x, $results;
        croak q{success detail field} if $field ne q{-};
    }
    else { croak q{error results} if $results ne q{-}; }
    return {
        kind     => $kind,
        name     => $name,
        case     => $case,
        callback => $callback,
        args     => \@args,
        status   => 0 + $status,
        results  => $results,
        field    => $field eq q{-} ? q{} : $field
    };
}

sub read_rows {
    my $path = $ENV{RICEMATH_CHEB_RESULTS};
    croak q{RICEMATH_CHEB_RESULTS must name the Rust fixture_results.tsv file}
        if !defined $path || $path eq q{};
    open my $file, q{<}, $path or croak "RICEMATH_CHEB_RESULTS: $!";
    my ( @rows, $end );
    while ( my $line = <$file> ) {
        chomp $line;
        croak q{record after END} if defined $end;
        if ( $line =~ /\AEND[ ]([0-9]+)\z/x ) { $end = 0 + $1; }
        else                                  { push @rows, decode_line($line); }
    }
    close $file or croak "RICEMATH_CHEB_RESULTS: $!";
    croak q{missing END count} if !defined $end;
    return ( \@rows, $end );
}

my %callbacks;

sub reference_callback {
    my ( $name, $kind ) = @_;
    my $key = "$name $kind";
    return $callbacks{$key} if exists $callbacks{$key};
    my @names = qw(const3 line poly5 exp runge nearpole abs osc nan);
    my ($index) = grep { $names[$_] eq $name } 0 .. $#names;
    croak "unknown callback: $name" if !defined $index;
    my $root      = File::Spec->rel2abs( dirname( dirname( dirname( dirname(__FILE__) ) ) ) );
    my $extension = $^O eq q{darwin} ? q{dylib} : q{so};

    # The fixture emitter build also makes this native library. Only callback values
    # come from it. Every routine under test goes through the public Perl sub.
    my @libraries = grep { -f $_ } (
        "$root/target/debug/libricemath_cheb_wasm.$extension",
        bsd_glob("$root/target/debug/deps/libricemath_cheb_wasm.$extension"),
        bsd_glob(
            "$root/target/debug/build/ricemath-cheb-wasm/*/out/libricemath_cheb_wasm.$extension")
    );
    croak q{native callback library missing after fixture emitter build} if !@libraries;
    my $ffi    = FFI::Platypus->new( api => 2, lib => $libraries[0] );
    my $scalar = $kind eq q{f32} ? q{float} : q{double};
    my $suffix = $kind eq q{f32} ? q{_f32}  : q{};
    my $function
        = $ffi->function( "rm_cheb_wasm_test_function$suffix", [ q{uint32}, $scalar ], $scalar );
    $callbacks{$key} = sub { return $function->call( $index, $_[0] ); };
    return $callbacks{$key};
}

sub call_row {
    my ($row) = @_;
    my ( $name, $kind ) = @{$row}{qw(name kind)};
    my $function
        = $kind eq q{f32}
        ? Math::RiceMath::Cheb->can("${name}_f32")
        : $functions{$name}[0];
    my @args = @{ $row->{args} };
    my @out;
    if ( $name =~ /\A(?:chebyshev_points|barycentric_weights)_/x ) {
        @out = (0) x $args[0];
        $function->( \@out );
        return \@out;
    }
    if ( $name =~ /\A(?:values|coeffs|values_first)_/x ) {
        @out = (0) x @args;
        $function->( \@args, \@out );
        return \@out;
    }
    if ( $name =~ /\A(?:eval_series|barycentric_eval|barycentric_eval_first)\z/x ) {
        my $x = shift @args;
        return [ $function->( \@args, $x ) ];
    }
    if ( $name eq q{eval_series_on} ) {
        my @interval = splice @args, 0, 2;
        my $x = shift @args;
        return [ $function->( \@interval, \@args, $x ) ];
    }
    if ( $name =~ /\A(?:derivative|integral|definite_integral)\z/x ) {
        my @interval = splice @args, 0, 2;
        return [ $function->( \@interval, \@args ) ] if $name eq q{definite_integral};
        @out = (0) x ( @args + ( $name eq q{integral} ) );
        $function->( \@interval, \@args, \@out );
        return \@out;
    }
    if ( $name eq q{series_add} || $name eq q{series_multiply} ) {
        my $size  = $name eq q{series_multiply} ? shift @args : undef;
        my $n     = shift @args;
        my @first = splice @args, 0, $n;
        $size = @first > @args ? scalar @first : scalar @args if !defined $size;
        @out  = (0) x $size;
        $function->( \@first, \@args, \@out );
        return \@out;
    }
    if ( $name eq q{hessenberg_eigenvalues} ) {
        my $n = shift @args;
        @out = (0) x $n;
        my @imag = (0) x $n;
        $function->( \@args, $n, \@out, \@imag );
        push @out, @imag;
        return \@out;
    }
    if ( $name eq q{series_multiply_x} || $name eq q{series_from_monomial} ) {
        @out = (0) x ( @args + ( $name eq q{series_multiply_x} ) );
        $function->( \@args, \@out );
        return \@out;
    }
    return call_roots_or_callback( $row, $function, \@args );
}

sub call_roots_or_callback {
    my ( $row, $function, $args ) = @_;
    my @args     = @{$args};
    my @interval = splice @args, 0, 2;
    my @out;
    if ( $row->{name} eq q{roots} ) {
        my $degree = @args > 1 ? @args - 1 : 0;
        $degree = 256 if $degree > 256;
        @out    = (0) x ( $degree || 1 );
        my @work  = (0) x ( $degree * $degree + 2 * $degree || 1 );
        my $count = $function->( \@interval, \@args, \@out, \@work );
        splice @out, $count;
    }
    else {
        my $callback = reference_callback( $row->{callback}, $row->{kind} );
        if ( $row->{name} eq q{from_fn} ) {
            @out = (0) x $args[0];
            my @work = (0) x @out;
            $function->( $callback, \@interval, \@out, \@work );
        }
        else {
            @out = (0) x $args[1];
            my @work  = (0) x $args[2];
            my $count = $function->( $callback, \@interval, $args[0], \@out, \@work );
            splice @out, $count;
        }
    }
    return \@out;
}

sub compare_row {
    my ($row) = @_;
    my $actual;
    my $ok    = eval { $actual = call_row($row); 1 };
    my $error = $@;
    my ( $status, $field ) = ( 0, q{} );
    if ( !$ok ) {
        return "unexpected exception: $error"
            if !blessed($error) || !$error->isa(q{Math::RiceMath::Cheb::Error});
        ( $status, $field ) = ( $error->kind, $error->field );
    }
    return "status: $status != $row->{status}"     if $status != $row->{status};
    return "detail field: $field != $row->{field}" if $field ne $row->{field};
    if ($ok) {
        my $encoded = join q{,}, map { bits( $_, $row->{kind} ) } @{$actual};
        return q{result bits or count differ} if $encoded ne $row->{results};
    }
    return;
}
1;
__END__

=head1 NAME

Replay - Replay Rust fixture results through the public Perl API

=head1 DESCRIPTION

read_rows requires RICEMATH_CHEB_RESULTS and reads R records and the END count.
compare_row checks the error kind, result bits and error detail field.
function_names lists the routines in the fixture emitter.

=head1 LICENSE

MIT OR Apache-2.0

=cut
