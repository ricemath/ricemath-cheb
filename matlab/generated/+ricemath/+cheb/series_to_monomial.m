function [out, err] = series_to_monomial(coeffs)
    % SERIES_TO_MONOMIAL  Chebyshev C library routine.
    %   out = ricemath.cheb.series_to_monomial(coeffs)
    % Inputs (dimensionless):
    %   coeffs: coefficient or value vector; real, double or single.
    % Outputs:
    %   out: result column vector; input precision.
    % Errors:
    %   ricemath:cheb:<kind name> with C error detail text.
    % Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_cheb_call(nargout, 'series_to_monomial', coeffs);
end
