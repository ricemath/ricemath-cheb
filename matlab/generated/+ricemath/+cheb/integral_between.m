function out = integral_between(interval, coeffs, u, v)
    % INTEGRAL_BETWEEN  Chebyshev C library routine.
    %   out = ricemath.cheb.integral_between(interval, coeffs, u, v)
    %
    % Inputs (dimensionless):
    %   interval: interval as [a b]; real, double or single.
    %   coeffs: coefficient or value vector; real, double or single.
    %   u: real array; real, double or single.
    %   v: real array; real, double or single.
    %
    % Outputs:
    %   out: result; input shape and precision.
    %
    % Errors:
    %   ricemath:cheb:<kind name> with C error detail text.
    %
    % Copyright (c) 2026 Kevin J. Rice
    out = ricemath_cheb_call('integral_between', interval, coeffs, u, v);
end
