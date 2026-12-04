function test_errors()
    % TEST_ERRORS  Check both output forms and each core error kind.
    %   Run through run_tests.
    % Copyright (c) 2026 Kevin J. Rice
end

%!test
%! % Given errors in either precision, detail must retain every set size.
%! for convert = {@double, @single}
%!   [r, err] = ricemath.cheb.from_fn_adaptive(@abs, convert{1}([-1 1]), ...
%!                                                convert{1}(1e-10), 17);
%!   assert(err.expected, uint64(33));
%!   assert(err.found, uint64(17));
%!   assert(err.reason, '');
%!   assert(~isfield(err, 'index') && ~isfield(err, 'expected_value'));
%! end

%!test
%! % Given invalid inputs, both forms must retain the C code and detail.
%! calls = {@() ricemath.cheb.eval_series([], 0), ...
%!          @() ricemath.cheb.eval_series(1, NaN), ...
%!          @() ricemath.cheb.eval_series(zeros(4098, 1), 0), ...
%!          @() ricemath.cheb.hessenberg_eigenvalues([1 2], 2), ...
%!          @() ricemath.cheb.from_fn_adaptive(@abs, [-1 1], 1e-10, 17), ...
%!          @() ricemath.cheb.from_fn_adaptive(@abs, [-1 1], 1e-10, 33)};
%! names = {'empty_slice', 'invalid_input', 'too_large', ...
%!          'length_mismatch', 'slice_too_short', 'no_convergence'};
%! fields = {'coeffs', 'x', 'coeffs', 'h', 'coeffs', ''};
%! codes = [261 513 258 259 1284 6];
%! for k = 1:numel(calls)
%!   [r, err] = calls{k}();
%!   assert(isempty(r));
%!   assert(err.kind_name, names{k});
%!   assert(err.field, fields{k});
%!   assert(err.status, codes(k));
%!   assert(err.code, err.status);
%!   assert(err.position, floor(err.status / 256) - 1);
%!   if k >= 3 && k <= 5
%!     assert(err.set, 3);
%!     assert(isa(err.expected, 'uint64') && isa(err.found, 'uint64'));
%!   else
%!     assert(err.set, 0);
%!     assert(~isfield(err, 'expected'));
%!   end
%!   try
%!     calls{k}();
%!     error('test:missing', 'expected error');
%!   catch thrown
%!     assert(thrown.identifier, ['ricemath:cheb:' names{k}]);
%!     assert(thrown.message, err.message);
%!   end
%! end
%!test
%! [r, err] = ricemath.cheb.eval_series(1, 0);
%! assert(r, 1);
%! assert(isempty(err));
%! [r, err] = ricemath.cheb.eval_series([1 2], zeros(0, 2));
%! assert(size(r), [0 2]);
%! assert(isempty(err));
%!test
%! [r, err] = ricemath.cheb.eval_series([], 0);
%! assert(err.message, 'slice coeffs is empty');
%! [r, err] = ricemath.cheb.eval_series(zeros(4098, 1), 0);
%! assert(err.message, 'coeffs = 4098 is above the limit 4097');
%! assert(err.expected, uint64(4097));
%! assert(err.found, uint64(4098));
%! [r, err] = ricemath.cheb.hessenberg_eigenvalues([1 2], 2);
%! assert(err.message, 'slice h has length 2, it must have length 4');
%! assert(err.expected, uint64(4));
%! assert(err.found, uint64(2));
%!test
%! try
%!   [r, err] = ricemath.cheb.from_fn(@(x) error('user:sample', 'failed'), [-1 1], 3);
%!   error('test:missing', 'expected callback error');
%! catch thrown
%!   assert(thrown.identifier, 'user:sample');
%! end

%!test
%! % Given an oversized output, C must supply the error in both forms.
%! for fun = {@ricemath.cheb.clenshaw_curtis_weights, @ricemath.cheb.fejer_weights}
%!   [r, err] = fun{1}(4098);
%!   assert(isempty(r));
%!   assert(err.status, 258);
%!   assert(err.expected, uint64(4097));
%!   assert(err.found, uint64(4098));
%!   assert(err.message, 'out = 4098 is above the limit 4097');
%!   try
%!     fun{1}(4098);
%!     error('test:missing', 'expected error');
%!   catch thrown
%!     assert(thrown.identifier, 'ricemath:cheb:too_large');
%!     assert(thrown.message, err.message);
%!   end
%! end
