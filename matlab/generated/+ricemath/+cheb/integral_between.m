function out = integral_between(interval, coeffs, u, v)
  % INTEGRAL_BETWEEN  Chebyshev routine rm_cheb_integral_between of the C library.
  %   out = ricemath.cheb.integral_between(interval, coeffs, u, v)
  %
  % Inputs:
  %   interval: interval as [a b]; real, double or single.
  %   coeffs: coefficient or value vector; real, double or single.
  %   u: real array; real, double or single.
  %   v: real array; real, double or single.
  %
  % Outputs:
  %   out: result, the shape of the array input; single when an input is single.
  %
  % Errors:
  %   ricemath:cheb:<kind name> with the error detail text of the C library.
  %
  % Copyright (c) 2026 Kevin J. Rice
  out = ricemath_cheb_call('integral_between', interval, coeffs, u, v);
end
