function [out, err] = barycentric_derivative(values, x)
    % BARYCENTRIC_DERIVATIVE  Chebyshev C library routine.
    %   out = ricemath.cheb.barycentric_derivative(values, x)
    % Inputs (dimensionless):
    %   values: coefficient or value vector; real, double or single.
    %   x: real array; real, double or single.
    % Outputs:
    %   out: result; input shape and precision.
    % Errors:
    %   ricemath:cheb:<kind name> with C error detail text.
    % Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_cheb_call(nargout, 'barycentric_derivative', values, x);
end
