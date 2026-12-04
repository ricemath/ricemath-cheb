function out = eval_series_on(interval, coeffs, t)
  % EVAL_SERIES_ON  Chebyshev routine rm_cheb_eval_series_on of the C library.
  %   out = ricemath.cheb.eval_series_on(interval, coeffs, t)
  %
  % Inputs:
  %   interval: interval as [a b]; real, double or single.
  %   coeffs: coefficient or value vector; real, double or single.
  %   t: real array; real, double or single.
  %
  % Outputs:
  %   out: result, the shape of the array input; single when an input is single.
  %
  % Errors:
  %   ricemath:cheb:<kind name> with the error detail text of the C library.
  %
  % Copyright (c) 2026 Kevin J. Rice
  out = ricemath_cheb_call('eval_series_on', interval, coeffs, t);
end
