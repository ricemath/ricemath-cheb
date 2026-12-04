function out = definite_integral(interval, coeffs)
    % DEFINITE_INTEGRAL  Chebyshev C library routine.
    %   out = ricemath.cheb.definite_integral(interval, coeffs)
    %
    % Inputs (dimensionless):
    %   interval: interval as [a b]; real, double or single.
    %   coeffs: coefficient or value vector; real, double or single.
    %
    % Outputs:
    %   out: result; input shape and precision.
    %
    % Errors:
    %   ricemath:cheb:<kind name> with C error detail text.
    %
    % Copyright (c) 2026 Kevin J. Rice
    out = ricemath_cheb_call('definite_integral', interval, coeffs);
end
