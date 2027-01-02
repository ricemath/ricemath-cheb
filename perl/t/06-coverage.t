package main;
use strict;
use warnings;
use Carp qw(croak);
use Test2::V0;
use FindBin              qw($Bin);
use Math::RiceMath::Cheb ();

# The names of the C header, without the prefix, that this folder has no function for. Each has a reason.
my %exceptions = (
    eval_series_batch    => 'the other languages get the batch calls with a later task',
    eval_series_on_batch => 'the other languages get the batch calls with a later task',

    coeffs_to_values_fast =>
        'same numbers as coeffs_to_values; the binding takes no work buffer for it',
    coeffs_to_values_first_fast =>
        'same numbers as coeffs_to_values_first; the binding takes no work buffer for it',
    values_to_coeffs_fast =>
        'same numbers as values_to_coeffs; the binding takes no work buffer for it',
    values_first_to_coeffs_fast =>
        'same numbers as values_first_to_coeffs; the binding takes no work buffer for it',
    error_kind      => 'the error class of the call gives the kind',
    error_kind_name => 'the loader uses it to name the error class',
    status_name     => 'the error object gives the status name',
    version         => 'the module has $VERSION',
);

# Work lengths count entries. The count is the same for both precisions.
my %aliases = ( fast_work_len_f32 => 'fast_work_len' );

my $header = "$Bin/../../capi/include/ricemath_cheb.h";
plan( skip_all => 'C header not found' ) if !-f $header;
open my $fh, '<', $header or croak "$header: $!";
local $/ = undef;
my $text = <$fh>;
close $fh or croak "$header: $!";
my %names = map { $_ => 1 } grep { !/_(?:f32|i64|ratio)$/x } $text =~ /\brm_cheb_([a-z0-9_]+)\(/gx;
my %has_f32 = map { $_ => 1 } $text =~ /\brm_cheb_([a-z0-9_]+)_f32\(/gx;
ok( scalar( keys %names ) > 40, 'Given the header, when read, then it lists the functions' );

for my $name ( sort keys %names ) {
    next if exists $exceptions{$name};
    for my $suffix ( q{}, ( $has_f32{$name} ? q{_f32} : () ) ) {
        my $c_name = $name . $suffix;
        my $export = $aliases{$c_name} // $c_name;
        ok( Math::RiceMath::Cheb->can($export),
            "Given the header, then Math::RiceMath::Cheb has $name$suffix" );
    }
}
ok( ( !grep { !length } values %exceptions ), 'Given the exceptions, then each has a reason' );
done_testing;
1;
