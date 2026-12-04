function out = barycentric_eval(values, x)
  % BARYCENTRIC_EVAL  Chebyshev routine rm_cheb_barycentric_eval of the C library.
  %   out = ricemath.cheb.barycentric_eval(values, x)
  %
  % Inputs:
  %   values: coefficient or value vector; real, double or single.
  %   x: real array; real, double or single.
  %
  % Outputs:
  %   out: result, the shape of the array input; single when an input is single.
  %
  % Errors:
  %   ricemath:cheb:<kind name> with the error detail text of the C library.
  %
  % Copyright (c) 2026 Kevin J. Rice
  out = ricemath_cheb_call('barycentric_eval', values, x);
end
