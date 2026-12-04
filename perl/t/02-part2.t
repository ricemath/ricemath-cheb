use strict;
use warnings;
use Test2::V0;
use Math::RiceMath::Cheb ();

my @out = (0, 0);
Math::RiceMath::Cheb::series_add([1, 2], [3, 4], \@out);
is(\@out, [4, 6], q{Given two series, when added, then their coefficients add});
done_testing;
