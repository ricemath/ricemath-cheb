function [out, err] = series_multiply(a, b, n)
    % SERIES_MULTIPLY  Chebyshev C library routine.
    %   out = ricemath.cheb.series_multiply(a, b, n)
    % Inputs (dimensionless):
    %   a: coefficient or value vector; real, double or single.
    %   b: coefficient or value vector; real, double or single.
    %   n: integer length or order; real, double or single.
    % Outputs:
    %   out: result column vector; input precision.
    % Errors:
    %   ricemath:cheb:<kind name> with C error detail text.
    % Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_cheb_call(nargout, 'series_multiply', a, b, n);
end
