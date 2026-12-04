% Chebyshev series use c_0, c_1, ... in rising degree order.
% Copyright (c) 2026 Kevin J. Rice
value = ricemath.cheb.eval_series([1 2 3], 0.5);
fprintf('value: %.12g\n', value);
area = ricemath.cheb.definite_integral([-1 1], [1 0 1]);
fprintf('integral: %.12g\n', area);
points = ricemath.cheb.chebyshev_points_second(3);
fprintf('points: %.12g %.12g %.12g\n', points);
product = ricemath.cheb.series_multiply([0 1], [0 1], 3);
fprintf('product: %.12g %.12g %.12g\n', product);
real_root = ricemath.cheb.roots(single([-1 1]), single([0.25 1]));
fprintf('root: %.12g\n', real_root);
[result, err] = ricemath.cheb.eval_series([], 0);
fprintf('error: %.12g %s %s\n', err.status, err.kind_name, err.field);
