package Math::RiceMath::Cheb::FFI;
use strict;
use warnings;
use Carp  qw(croak);
use POSIX qw(nan);
## no critic (Modules::ProhibitMultiplePackages) -- The C records stay in this internal module.
use FFI::Platypus 2.00;
use FFI::Platypus::Buffer qw(scalar_to_pointer);
use File::Basename        qw(dirname);
use File::Spec;
use Math::RiceMath::Cheb::Error;
{

    package Math::RiceMath::Cheb::FFI::Slice;
    use FFI::Platypus::Record;
    record_layout_1( q{opaque} => q{ptr}, q{size_t} => q{len} );
}
{

    package Math::RiceMath::Cheb::FFI::Interval;
    use FFI::Platypus::Record;
    record_layout_1( q{double} => q{a}, q{double} => q{b} );
}
{

    package Math::RiceMath::Cheb::FFI::Interval32;
    use FFI::Platypus::Record;
    record_layout_1( q{float} => q{a}, q{float} => q{b} );
}
{

    package Math::RiceMath::Cheb::FFI::Detail;
    use FFI::Platypus::Record;
    record_layout_1(
        q{sint32}      => q{code},
        q{uint32}      => q{set},
        q{uint64}      => q{expected},
        q{uint64}      => q{found},
        q{uint64}      => q{index},
        q{double}      => q{expected_value},
        q{double}      => q{found_value},
        q{string(32)}  => q{field},
        q{string(128)} => q{reason}
    );
}
{

    package Math::RiceMath::Cheb::FFI::MinimaxResult;
    use FFI::Platypus::Record;
    record_layout_1(
        q{double} => q{levelled_error},
        q{double} => q{max_error},
        q{size_t} => q{iterations},
        q{sint32} => q{status}
    );
}
{

    package Math::RiceMath::Cheb::FFI::MinimaxResult32;
    use FFI::Platypus::Record;
    record_layout_1(
        q{float}  => q{levelled_error},
        q{float}  => q{max_error},
        q{size_t} => q{iterations},
        q{sint32} => q{status}
    );
}
my $ffi;
my $releases = q{https://github.com/ricemath/ricemath-cheb/releases};

sub library_names {
    my ($os) = @_;
    $os //= $^O;
    return (qw(ricemath_cheb_capi.dll libricemath_cheb_capi.dll)) if $os eq q{MSWin32};
    return (q{libricemath_cheb_capi.dylib})                       if $os eq q{darwin};
    return (q{libricemath_cheb_capi.so});
}

sub search_dirs {
    my ($os) = @_;
    $os //= $^O;
    my $sep  = $os eq q{MSWin32} ? q{;} : q{:};
    my @dirs = map { split /\Q$sep\E/x, $_ }
        grep { defined && length } @ENV{qw(LD_LIBRARY_PATH DYLD_LIBRARY_PATH)};
    push @dirs, split /\Q$sep\E/x, $ENV{PATH} // q{} if $os eq q{MSWin32};
    push @dirs, qw(/usr/local/lib /usr/lib /opt/homebrew/lib);
    return grep {length} @dirs;
}

sub first_in {
    my ( $dirs, $names ) = @_;
    for my $dir ( @{$dirs} ) {
        for my $name ( @{$names} ) {
            my $path = File::Spec->catfile( $dir, $name );
            return $path if -f $path;
        }
    }
    return;
}

sub alien_library {
    my ($names) = @_;
    my %want    = map { ( $_ => 1 ) } @{$names};
    my $fits    = sub {
        my ($path) = @_;
        return
            defined $path && !ref $path && -f $path && $want{ ( File::Spec->splitpath($path) )[2] };
    };
    my $found = eval {
        require Alien::RiceMath;
        if ( Alien::RiceMath->can(q{library_for}) ) {
            my $path = Alien::RiceMath->library_for(q{ricemath_cheb_capi});
            return $path if $fits->($path);
        }
        for my $path ( Alien::RiceMath->dynamic_libs ) {
            return $path if $fits->($path);
        }
        return;
    };
    return $found;
}

sub find_library {
    my ($os)  = @_;
    my @names = library_names($os);
    my $env   = $ENV{RICEMATH_CHEB_LIB};
    if ( defined $env && length $env ) {
        return $env if -f $env;
        Math::RiceMath::Cheb::Error::LibraryNotFound->throw(
            message => "C library missing: RICEMATH_CHEB_LIB=$env does not exist; "
                . "expected $names[0]; prebuilt archives: $releases" );
    }
    my $found = alien_library( \@names );
    return $found if $found;
    $found = first_in(
        [ map { File::Spec->catdir( $_, q{auto/share/dist/Math-RiceMath-Cheb} ) } @INC ], \@names );
    return $found if $found;
    my $checked = eval {
        require FFI::CheckLib;
        FFI::CheckLib::find_lib( lib => q{ricemath_cheb_capi} );
    };
    return $checked if $checked && -f $checked;
    $found = first_in( [ search_dirs($os) ], \@names );
    return $found if $found;
    my $root = File::Spec->rel2abs(
        dirname( dirname( dirname( dirname( dirname( dirname(__FILE__) ) ) ) ) ) );
    $found = first_in( ["$root/target/release"], \@names );
    return $found if $found;
    Math::RiceMath::Cheb::Error::LibraryNotFound->throw(
        message => "C library missing: set RICEMATH_CHEB_LIB to the path of $names[0]; "
            . "prebuilt archives: $releases" );
    return;
}

sub instance {
    return $ffi if $ffi;
    $ffi = FFI::Platypus->new( api => 2, lib => find_library() );
    return $ffi;
}

sub callback {
    my ( $f, $saved ) = @_;
    return instance()->closure(
        sub {
            return nan(0) if @{$saved};
            my $result;
            my $ok = eval { $result = $f->( $_[0] ); 1 };
            if ( !$ok ) { @{$saved} = ($@); return nan(0); }
            return $result;
        }
    );
}

sub arguments {
    my ( $kinds, $values, $single, $pack, $saved ) = @_;
    my ( @args, @buffers, @outputs );
    for my $index ( 0 .. $#{$kinds} ) {
        my ( $kind, $value ) = ( $kinds->[$index], $values->[$index] );
        if ( $kind eq q{i} ) {
            my $class = q{Math::RiceMath::Cheb::FFI::Interval} . ( $single ? q{32} : q{} );
            push @args, $class->new( a => $value->[0], b => $value->[1] );
        }
        elsif ( $kind eq q{s} || $kind eq q{m} ) {
            push @buffers, pack $pack, @{$value};
            push @args,
                Math::RiceMath::Cheb::FFI::Slice->new(
                ptr => scalar_to_pointer( $buffers[-1] ),
                len => scalar @{$value}
                );
            push @outputs, [ $value, $#buffers ] if $kind eq q{m};
        }
        elsif ( $kind eq q{c} ) { push @args, callback( $value, $saved ), undef; }
        else                    { push @args, $value; }
    }
    return ( \@args, \@buffers, \@outputs );
}

sub binding {
    my ( $name, $signature, $single, $scalar ) = @_;
    if ( $scalar == 4 ) {

        # C order is (..., out, work): out comes before the last (work) argument.
        my @with_out = ( @{$signature}[ 0 .. $#{$signature} - 1 ], q{out:m}, $signature->[-1] );
        my $inner    = binding( $name, \@with_out, $single, 0 );
        return sub {
            my @out  = (0) x 4;
            my @args = @_;
            my $work = pop @args;
            $inner->( @args, \@out, $work );
            return \@out;
        };
    }
    my $type     = $single ? q{float} : q{double};
    my $pack     = $single ? q{f*}    : q{d*};
    my $interval = q{record(Math::RiceMath::Cheb::FFI::Interval} . ( $single ? q{32} : q{} ) . q{)};
    my %types    = (
        s => q{record(Math::RiceMath::Cheb::FFI::Slice)},
        m => q{record(Math::RiceMath::Cheb::FFI::Slice)},
        i => $interval,
        n => q{size_t},
        v => $type
    );
    my @kinds = map { ( split /:/x )[1] } @{$signature};
    my @types = map { $_ eq q{c} ? ( "($type,opaque)->$type", q{opaque} ) : $types{$_} } @kinds;
    push @types, $scalar == 2 ? q{size_t*} : "$type*" if $scalar;
    push @types, "$type*" if $scalar == 3;    # a second number: the standard deviation
    push @types, q{record(Math::RiceMath::Cheb::FFI::Detail)*};
    my ( $function, $kind_name );
    return sub {
        croak "Wrong argument count for $name\n" if @_ != @kinds;
        $function //= instance()->function( $name => \@types => q{sint32} );
        $kind_name
            //= instance()->function( q{rm_cheb_error_kind_name} => [q{sint32}] => q{string} );
        my @saved;
        my ( $args, $buffers, $outputs ) = arguments( \@kinds, \@_, $single, $pack, \@saved );
        my $result = 0;
        my $spread = 0;
        push @{$args}, \$result if $scalar;
        push @{$args}, \$spread if $scalar == 3;
        my $detail = Math::RiceMath::Cheb::FFI::Detail->new;
        my $status = $function->call( @{$args}, $detail );
        ## no critic (ErrorHandling::RequireCarping) -- Preserve the callback exception unchanged.
        die $saved[0] if @saved;
        croak( Math::RiceMath::Cheb::Error->from_detail( $detail, $kind_name->call($status) ) )
            if $status;
        for my $output ( @{$outputs} ) {
            @{ $output->[0] } = unpack $pack, $buffers->[ $output->[1] ];
        }
        return ( $result, $spread ) if $scalar == 3;
        return $scalar ? $result : undef;
    };
}

# The minimax functions: a result record, one or two callbacks, and `tol` and `max_iter` before the buffers.
sub minimax_binding {
    my ( $name, $single, $weighted ) = @_;
    my $type   = $single ? q{float} : q{double};
    my $pack   = $single ? q{f*}    : q{d*};
    my $suffix = $single ? q{32}    : q{};
    my $slice  = q{record(Math::RiceMath::Cheb::FFI::Slice)};
    my @types  = ( "($type,opaque)->$type", q{opaque} );
    push @types, "($type,opaque)->$type", q{opaque} if $weighted;
    push @types, q{record(Math::RiceMath::Cheb::FFI::Interval} . $suffix . q{)},
        $type, q{size_t}, $slice, $slice,
        q{record(Math::RiceMath::Cheb::FFI::MinimaxResult} . $suffix . q{)*},
        q{record(Math::RiceMath::Cheb::FFI::Detail)*};
    my $function;
    my $count = $weighted ? 7 : 6;
    return sub {
        croak "Wrong argument count for $name\n" if @_ != $count;
        $function //= instance()->function( $name => \@types => q{sint32} );
        my @saved;
        my ( $f, @rest ) = @_;
        my $w = $weighted ? shift @rest : undef;
        my ( $interval, $tol, $max_iter, $coeffs, $work ) = @rest;
        my @buffers = ( pack( $pack, @{$coeffs} ), pack( $pack, @{$work} ) );
        my @slices  = map {
            Math::RiceMath::Cheb::FFI::Slice->new(
                ptr => scalar_to_pointer( $buffers[$_] ),
                len => scalar @{ [ $coeffs, $work ]->[$_] }
            )
        } 0, 1;
        my $class = q{Math::RiceMath::Cheb::FFI::Interval} . $suffix;
        my @args  = ( callback( $f, \@saved ), undef );
        push @args, callback( $w, \@saved ), undef if $weighted;
        my $result = ( q{Math::RiceMath::Cheb::FFI::MinimaxResult} . $suffix )->new(
            levelled_error => 0,
            max_error      => 0,
            iterations     => 0,
            status         => 0
        );
        my $detail = Math::RiceMath::Cheb::FFI::Detail->new;
        my $status
            = $function->call( @args, $class->new( a => $interval->[0], b => $interval->[1] ),
            $tol, $max_iter, @slices, $result, $detail );
        ## no critic (ErrorHandling::RequireCarping) -- Preserve the callback exception unchanged.
        die $saved[0] if @saved;
        if ($status) {
            my $kind_name
                = instance()->function( q{rm_cheb_error_kind_name} => [q{sint32}] => q{string} );
            croak( Math::RiceMath::Cheb::Error->from_detail( $detail, $kind_name->call($status) ) );
        }
        @{$coeffs} = unpack $pack, $buffers[0];
        @{$work}   = unpack $pack, $buffers[1];
        return {
            levelled_error => $result->levelled_error,
            max_error      => $result->max_error,
            iterations     => $result->iterations,
            status         => $result->status,
        };
    };
}

sub work_len_binding {
    my ($name) = @_;
    $name //= q{minimax_work_len};
    my $function;
    return sub {
        croak "Wrong argument count for $name\n" if @_ != 1;
        $function
            //= instance()
            ->function( q{rm_cheb_}
                . $name                                                                  =>
                [ q{size_t}, q{size_t*}, q{record(Math::RiceMath::Cheb::FFI::Detail)*} ] =>
                q{sint32} );
        my $len    = 0;
        my $detail = Math::RiceMath::Cheb::FFI::Detail->new;
        my $status = $function->call( $_[0], \$len, $detail );
        if ($status) {
            my $kind_name
                = instance()->function( q{rm_cheb_error_kind_name} => [q{sint32}] => q{string} );
            croak( Math::RiceMath::Cheb::Error->from_detail( $detail, $kind_name->call($status) ) );
        }
        return $len;
    };
}
1;
__END__
=head1 NAME

Math::RiceMath::Cheb::FFI - Internal C records and call adapter

=head1 DESCRIPTION

The loader uses RICEMATH_CHEB_LIB when set. Otherwise it uses the release
shared library under the repository root. Each call owns its buffers and detail.
The interval argument is an array reference [a, b]. Slices are array references.

=head1 LICENSE

MIT OR Apache-2.0

=cut
