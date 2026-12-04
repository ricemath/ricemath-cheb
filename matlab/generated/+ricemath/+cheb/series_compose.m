function out = series_compose(f, g)
    % SERIES_COMPOSE  Chebyshev C library routine.
    %   out = ricemath.cheb.series_compose(f, g)
    % Inputs (dimensionless):
    %   f: coefficient or value vector; real, double or single.
    %   g: coefficient or value vector; real, double or single.
    % Outputs:
    %   out: result column vector; input precision.
    % Errors:
    %   ricemath:cheb:<kind name> with C error detail text.
    % Copyright (c) 2026 Kevin J. Rice
    out = ricemath_cheb_call('series_compose', f, g);
end
