function test_shapes()
    % TEST_SHAPES  Tests of vector outputs and guarded callbacks.
    %   Run through run_tests.
    % Copyright (c) 2026 Kevin J. Rice
end

%!test
%! assert(ricemath.cheb.series_add([1 2], [3 4 5]), [4; 6; 5]);
%!test
%! try
%!   ricemath.cheb.from_fn(@(x) error('user:sample', 'sample failed'), [-1 1], 3);
%!   assert(false);
%! catch err
%!   assert(err.identifier, 'user:sample');
%! end
%!test
%! [status, skipped] = system('python3 -I tools/matlab/gen_mex.py --list-skipped');
%! assert(status, 0);
%! names = regexp(strtrim(skipped), '\n', 'split');
%! assert(names, {'barycentric_derivative: missing C export', ...
%!                'barycentric_derivative_first: missing C export', ...
%!                'series_compose: missing C export', ...
%!                'series_extrema: missing C export', ...
%!                'series_quotient: missing C export'});

%!test
%! % Expected bits from one direct Rust run of each named function (f64).
%! cases = {};
%! cases{end+1} = {@() ricemath.cheb.series_add([1 2 3], [1 2 3]), '4000000000000000 4010000000000000 4018000000000000' };
%! cases{end+1} = {@() ricemath.cheb.series_multiply([1 2 3], [1 2 3], 3), '401E000000000000 4024000000000000 4020000000000000' };
%! cases{end+1} = {@() ricemath.cheb.series_from_monomial([1 2 3]), '4004000000000000 4000000000000000 3FF8000000000000' };
%! cases{end+1} = {@() ricemath.cheb.series_to_monomial([1 2 3]), 'C000000000000000 4000000000000000 4018000000000000' };
%! cases{end+1} = {@() ricemath.cheb.derivative([-1 1], [1 2 3]), '4000000000000000 4028000000000000 0000000000000000' };
%! cases{end+1} = {@() ricemath.cheb.derivative_n([-1 1], [1 2 3], 2), '4028000000000000 0000000000000000 0000000000000000' };
%! cases{end+1} = {@() ricemath.cheb.chebyshev_points_first(3), 'BFEBB67AE8584CAA 0000000000000000 3FEBB67AE8584CAA' };
%! cases{end+1} = {@() ricemath.cheb.chebyshev_points_second(3), 'BFF0000000000000 0000000000000000 3FF0000000000000' };
%! cases{end+1} = {@() ricemath.cheb.barycentric_weights_first(3), '3FDFFFFFFFFFFFFF BFF0000000000000 3FDFFFFFFFFFFFFF' };
%! cases{end+1} = {@() ricemath.cheb.barycentric_weights_second(3), '3FE0000000000000 BFF0000000000000 3FE0000000000000' };
%! cases{end+1} = {@() ricemath.cheb.clenshaw_curtis_weights(3), '3FD5555555555556 3FF5555555555555 3FD5555555555556' };
%! cases{end+1} = {@() ricemath.cheb.fejer_weights(3), '3FDC71C71C71C71C 3FF1C71C71C71C71 3FDC71C71C71C71C' };
%! cases{end+1} = {@() ricemath.cheb.values_to_coeffs([1 2 3]), '4000000000000000 3FEFFFFFFFFFFFFF 0000000000000000' };
%! cases{end+1} = {@() ricemath.cheb.coeffs_to_values([1 2 3]), '4000000000000000 C000000000000000 4018000000000000' };
%! cases{end+1} = {@() ricemath.cheb.values_first_to_coeffs([1 2 3]), '4000000000000000 3FF279A74590331C 3CB5555555555555' };
%! cases{end+1} = {@() ricemath.cheb.coeffs_to_values_first([1 2 3]), '3FE8930A2F4F66AC C000000000000000 4010ED9EBA16132A' };
%! cases{end+1} = {@() ricemath.cheb.from_fn(@(x) x*x, [-1 1], 3), '3FE0000000000000 8000000000000000 3FE0000000000000' };
%! cases{end+1} = {@() ricemath.cheb.series_multiply_x([1 2 3]), '3FF0000000000000 4004000000000000 3FF0000000000000 3FF8000000000000' };
%! cases{end+1} = {@() ricemath.cheb.integral([-1 1], [1 2 3]), 'BFE0000000000000 BFE0000000000000 3FE0000000000000 3FE0000000000000' };
%! cases{end+1} = {@() ricemath.cheb.eval_series([1 2 3], 0.5), '3FE0000000000000' };
%! cases{end+1} = {@() ricemath.cheb.eval_series_on([-1 1], [1 2 3], 0.5), '3FE0000000000000' };
%! cases{end+1} = {@() ricemath.cheb.definite_integral([-1 1], [1 2 3]), '0000000000000000' };
%! cases{end+1} = {@() ricemath.cheb.derivative_at([-1 1], [1 2 3], 0.5), '4020000000000000' };
%! cases{end+1} = {@() ricemath.cheb.integral_between([-1 1], [1 2 3], 0, 0.5), 'BFE0000000000000' };
%! cases{end+1} = {@() ricemath.cheb.barycentric_eval([1 2 3], 0.5), '4003FFFFFFFFFFFF' };
%! cases{end+1} = {@() ricemath.cheb.barycentric_eval_first([1 2 3], 0.5), '40049E69D1640CC7' };
%! cases{end+1} = {@() ricemath.cheb.roots([-1 1], [0 1]), '0000000000000000' };
%! cases{end+1} = {@() ricemath.cheb.hessenberg_eigenvalues([1 2 0 3], 2), '3FF0000000000000 4008000000000000' };
%! cases{end+1} = {@() ricemath.cheb.from_fn_adaptive(@(x) x*x, [-1 1], 1e-10, 33), '3FDFFFFFFFFFFFFF BC96000000000000 3FE0000000000000' };
%! for k = 1:numel(cases)
%!   got = cases{k}{1}();
%!   want = hex2num(char(strsplit(cases{k}{2})));
%!   assert(size(got), size(want));
%!   assert(typecast(real(got), 'uint64'), typecast(want, 'uint64'));
%! end

%!test
%! bad = {@() ricemath.cheb.series_add([], 1), ...
%!        @() ricemath.cheb.series_multiply([], 1, 1), ...
%!        @() ricemath.cheb.series_multiply_x([]), ...
%!        @() ricemath.cheb.series_from_monomial([]), ...
%!        @() ricemath.cheb.series_to_monomial([]), ...
%!        @() ricemath.cheb.derivative([-1 1], []), ...
%!        @() ricemath.cheb.integral([-1 1], []), ...
%!        @() ricemath.cheb.definite_integral([-1 1], []), ...
%!        @() ricemath.cheb.derivative_at([-1 1], [], 0), ...
%!        @() ricemath.cheb.derivative_n([-1 1], [], 1), ...
%!        @() ricemath.cheb.integral_between([-1 1], [], 0, 1), ...
%!        @() ricemath.cheb.clenshaw_curtis_weights(0), ...
%!        @() ricemath.cheb.fejer_weights(0), ...
%!        @() ricemath.cheb.eval_series([], 0), ...
%!        @() ricemath.cheb.eval_series_on([-1 1], [], 0), ...
%!        @() ricemath.cheb.chebyshev_points_first(0), ...
%!        @() ricemath.cheb.chebyshev_points_second(0), ...
%!        @() ricemath.cheb.barycentric_weights_first(0), ...
%!        @() ricemath.cheb.barycentric_weights_second(0), ...
%!        @() ricemath.cheb.barycentric_eval([], 0), ...
%!        @() ricemath.cheb.barycentric_eval_first([], 0), ...
%!        @() ricemath.cheb.roots([-1 1], []), ...
%!        @() ricemath.cheb.values_to_coeffs([]), ...
%!        @() ricemath.cheb.coeffs_to_values([]), ...
%!        @() ricemath.cheb.values_first_to_coeffs([]), ...
%!        @() ricemath.cheb.coeffs_to_values_first([]), ...
%!        @() ricemath.cheb.from_fn(@(x) x, [-1 1], 0)};
%! for k = 1:numel(bad)
%!   try
%!     bad{k}();
%!     assert(false);
%!   catch err
%!     assert(err.identifier, 'ricemath:cheb:empty_slice');
%!   end
%! end
%!test
%! calls = {@() ricemath.cheb.hessenberg_eigenvalues([1 2], 2), ...
%!          @() ricemath.cheb.from_fn_adaptive(@(x) x, [-1 1], 1e-8, 17)};
%! kinds = {'length_mismatch', 'slice_too_short'};
%! for k = 1:numel(calls)
%!   try
%!     calls{k}();
%!     assert(false);
%!   catch err
%!     assert(err.identifier, ['ricemath:cheb:' kinds{k}]);
%!   end
%! end
%!test
%! for f = {@(x) [x x], @(x) x+1i, @(x) 'text'}
%!   try
%!     ricemath.cheb.from_fn(f{1}, [-1 1], 3);
%!     assert(false);
%!   catch err
%!     assert(err.identifier, 'ricemath:cheb:callback');
%!   end
%! end
%!test
%! y = ricemath.cheb.hessenberg_eigenvalues([0 -1 1 0], 2);
%! assert(real(y), [0; 0]);
%! assert(imag(y), [-1; 1]);
%! y = ricemath.cheb.from_fn(@(x) ricemath.cheb.eval_series([0 1], x), [-1 1], 3);
%! assert(y, [0; 1; 0]);
%! y = ricemath.cheb.series_add(single([1 2]), [3 4 5]);
%! assert(class(y), 'single');
%! assert(y, single([4; 6; 5]));
%! assert(size(ricemath.cheb.roots([-1 1], 2)), [0 1]);
%! assert(size(ricemath.cheb.eval_series([1 2], zeros(0, 2))), [0 2]);
%!error <vectors> ricemath.cheb.series_add(ones(2), 1)
%!error <integer> ricemath.cheb.chebyshev_points_first(1.5)

%!test
%! % Both callback forms must keep the user identifier after the C call.
%! try
%!   ricemath.cheb.from_fn_adaptive(@(x) error('user:adaptive', 'failed'), [-1 1], 1e-8, 33);
%!   assert(false);
%! catch err
%!   assert(err.identifier, 'user:adaptive');
%! end
%! y = ricemath.cheb.from_fn(@(x) double(isa(x, 'single')), single([-1 1]), 1);
%! assert(y, single(1));
%!test
%! assert(ricemath.cheb.derivative_n([-1 1], [1 2], 10000), [0; 0]);
