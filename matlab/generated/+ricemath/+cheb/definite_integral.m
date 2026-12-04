function out = definite_integral(interval, coeffs)
  % DEFINITE_INTEGRAL  Chebyshev routine rm_cheb_definite_integral of the C library.
  %   out = ricemath.cheb.definite_integral(interval, coeffs)
  %
  % Inputs:
  %   interval: interval as [a b]; real, double or single.
  %   coeffs: coefficient or value vector; real, double or single.
  %
  % Outputs:
  %   out: result, the shape of the array input; single when an input is single.
  %
  % Errors:
  %   ricemath:cheb:<kind name> with the error detail text of the C library.
  %
  % Copyright (c) 2026 Kevin J. Rice
  out = ricemath_cheb_call('definite_integral', interval, coeffs);
end
