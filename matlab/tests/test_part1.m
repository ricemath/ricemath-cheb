function test_part1()
    % TEST_PART1  Tests of the MEX gateway and the generated wrappers, part 1.
    %   Run through run_tests; the %! blocks below are the tests.
    %
    % Copyright (c) 2026 Kevin J. Rice
end

%!test
%! % Expected bits from one Rust run: eval_series([1 2 3], 0.5) = 0.5 = 0x3FE0000000000000.
%! y = ricemath.cheb.eval_series([1 2 3], 0.5);
%! assert(typecast(y, 'uint64'), uint64(0x3FE0000000000000));
%! % Same bits as Rust: a result of a second module, the degree-zero integral over [-1, 1].
%! y = ricemath.cheb.definite_integral([-1 1], 1);
%! assert(typecast(y, 'uint64'), typecast(2, 'uint64'));
%! % Third module: Rust barycentric_eval([1], 0.5) gives 1, bits 0x3FF0000000000000.
%! assert(typecast(ricemath.cheb.barycentric_eval(1, 0.5), 'uint64'), ...
%!        typecast(1, 'uint64'));
%! % single input gives single output.
%! y = ricemath.cheb.eval_series(single([1 2 3]), single(0.5));
%! assert(class(y), 'single');
%! assert(typecast(y, 'uint32'), uint32(0x3F000000));
%!test
%! x = [0.1 0.2; 0.3 0.4];
%! y = ricemath.cheb.eval_series([1 2 3], x);
%! assert(size(y), size(x));
%!test
%! try
%!   ricemath.cheb.eval_series([], 0.5);
%!   assert(false);
%! catch err
%!   assert(err.identifier, 'ricemath:cheb:empty_slice');
%! end
%!test
%! fid = fopen(fullfile(pwd, 'Cargo.toml'));
%! txt = fread(fid, Inf, 'char=>char')';
%! fclose(fid);
%! tok = regexp(txt, 'version\s*=\s*"([^"]+)"', 'tokens', 'once');
%! assert(ricemath.cheb.version(), tok{1});
%!test
%! names = ricemath_cheb_mex('functions');
%! for k = 1:numel(names)
%!   assert(exist(['ricemath.cheb.' names{k}]) > 0 || ...
%!          exist(fullfile('matlab', 'generated', '+ricemath', '+cheb', ...
%!                         [names{k} '.m']), 'file') == 2);
%! end
%!error <full real> ricemath.cheb.eval_series(sparse(1), 0)
