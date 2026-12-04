function [out, err] = series_multiply_x(coeffs)
    % SERIES_MULTIPLY_X  Chebyshev C library routine.
    %   out = ricemath.cheb.series_multiply_x(coeffs)
    % Inputs (dimensionless):
    %   coeffs: coefficient or value vector; real, double or single.
    % Outputs:
    %   out: result column vector; input precision.
    % Errors:
    %   ricemath:cheb:<kind name> with C error detail text.
    % Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_cheb_call(nargout, 'series_multiply_x', coeffs);
end
