function [out, err] = series_from_monomial(a)
    % SERIES_FROM_MONOMIAL  Chebyshev C library routine.
    %   out = ricemath.cheb.series_from_monomial(a)
    % Inputs (dimensionless):
    %   a: coefficient or value vector; real, double or single.
    % Outputs:
    %   out: result column vector; input precision.
    % Errors:
    %   ricemath:cheb:<kind name> with C error detail text.
    % Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_cheb_call(nargout, 'series_from_monomial', a);
end
