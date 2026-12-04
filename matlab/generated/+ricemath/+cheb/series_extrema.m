function [out, err] = series_extrema(interval, coeffs)
    % SERIES_EXTREMA  Chebyshev C library routine.
    %   out = ricemath.cheb.series_extrema(interval, coeffs)
    % Inputs (dimensionless):
    %   interval: interval as [a b]; real, double or single.
    %   coeffs: coefficient or value vector; real, double or single.
    % Outputs:
    %   out: result column vector; input precision.
    % Errors:
    %   ricemath:cheb:<kind name> with C error detail text.
    % Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_cheb_call(nargout, 'series_extrema', interval, coeffs);
end
