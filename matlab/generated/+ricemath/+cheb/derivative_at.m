function out = derivative_at(interval, coeffs, t)
    % DERIVATIVE_AT  Chebyshev C library routine.
    %   out = ricemath.cheb.derivative_at(interval, coeffs, t)
    %
    % Inputs (dimensionless):
    %   interval: interval as [a b]; real, double or single.
    %   coeffs: coefficient or value vector; real, double or single.
    %   t: real array; real, double or single.
    %
    % Outputs:
    %   out: result; input shape and precision.
    %
    % Errors:
    %   ricemath:cheb:<kind name> with C error detail text.
    %
    % Copyright (c) 2026 Kevin J. Rice
    out = ricemath_cheb_call('derivative_at', interval, coeffs, t);
end
