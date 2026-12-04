function [out, err] = series_compose(f, g, n)
    % SERIES_COMPOSE  Chebyshev C library routine.
    %   out = ricemath.cheb.series_compose(f, g, n)
    % Inputs (dimensionless):
    %   f: coefficient or value vector; real, double or single.
    %   g: coefficient or value vector; real, double or single.
    %   n: integer length or order; real, double or single.
    % Outputs:
    %   out: result column vector; input precision.
    % Errors:
    %   ricemath:cheb:<kind name> with C error detail text.
    % Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_cheb_call(nargout, 'series_compose', f, g, n);
end
