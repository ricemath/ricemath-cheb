function out = eval_series(coeffs, x)
  % EVAL_SERIES  Chebyshev routine rm_cheb_eval_series of the C library.
  %   out = ricemath.cheb.eval_series(coeffs, x)
  %
  % Inputs:
  %   coeffs: coefficient or value vector; real, double or single.
  %   x: real array; real, double or single.
  %
  % Outputs:
  %   out: result, the shape of the array input; single when an input is single.
  %
  % Errors:
  %   ricemath:cheb:<kind name> with the error detail text of the C library.
  %
  % Copyright (c) 2026 Kevin J. Rice
  out = ricemath_cheb_call('eval_series', coeffs, x);
end
