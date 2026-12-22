use strict;
use warnings;
use ExtUtils::MakeMaker;

WriteMakefile(
    NAME             => 'Math::RiceMath::Cheb',
    VERSION_FROM     => 'lib/Math/RiceMath/Cheb.pm',
    ABSTRACT_FROM    => 'lib/Math/RiceMath/Cheb.pm',
    MIN_PERL_VERSION => '5.020',
    PREREQ_PM        => { 'FFI::Platypus' => '2.00', 'Alien::RiceMath' => 0 },
    TEST_REQUIRES    => { 'Test2::V0'     => 0 },
    LICENSE          => 'mit',
    AUTHOR           => 'Kevin J. Rice <info@ricemath.com>',
    META_MERGE       => {
        'meta-spec' => { version => 2 },
        license     => [qw(mit apache_2_0)],
        resources   => {
            homepage   => 'https://github.com/ricemath/ricemath-cheb/blob/HEAD/docs/perl.md',
            repository => {
                type => 'git',
                url  => 'https://github.com/ricemath/ricemath-cheb.git',
                web  => 'https://github.com/ricemath/ricemath-cheb',
            },
            bugtracker => { web => 'https://github.com/ricemath/ricemath-cheb/issues' },
        },
    },
);
