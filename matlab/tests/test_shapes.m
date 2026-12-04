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
