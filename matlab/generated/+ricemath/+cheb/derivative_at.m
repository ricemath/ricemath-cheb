function out = derivative_at(interval, coeffs, t)
  % DERIVATIVE_AT  Chebyshev routine rm_cheb_derivative_at of the C library.
  %   out = ricemath.cheb.derivative_at(interval, coeffs, t)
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
  out = ricemath_cheb_call('derivative_at', interval, coeffs, t);
end
