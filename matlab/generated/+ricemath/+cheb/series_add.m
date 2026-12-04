function out = series_add(a, b)
    % SERIES_ADD  Chebyshev C library routine.
    %   out = ricemath.cheb.series_add(a, b)
    % Inputs (dimensionless):
    %   a: coefficient or value vector; real, double or single.
    %   b: coefficient or value vector; real, double or single.
    % Outputs:
    %   out: result column vector; input precision.
    % Errors:
    %   ricemath:cheb:<kind name> with C error detail text.
    % Copyright (c) 2026 Kevin J. Rice
    out = ricemath_cheb_call('series_add', a, b);
end
