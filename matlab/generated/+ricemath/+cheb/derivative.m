function [out, err] = derivative(interval, coeffs)
    % DERIVATIVE  Chebyshev C library routine.
    %   out = ricemath.cheb.derivative(interval, coeffs)
    % Inputs (dimensionless):
    %   interval: interval as [a b]; real, double or single.
    %   coeffs: coefficient or value vector; real, double or single.
    % Outputs:
    %   out: result column vector; input precision.
    % Errors:
    %   ricemath:cheb:<kind name> with C error detail text.
    % Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_cheb_call(nargout, 'derivative', interval, coeffs);
end
