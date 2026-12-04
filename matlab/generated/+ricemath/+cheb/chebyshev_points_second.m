function [out, err] = chebyshev_points_second(n)
    % CHEBYSHEV_POINTS_SECOND  Chebyshev C library routine.
    %   out = ricemath.cheb.chebyshev_points_second(n)
    % Inputs (dimensionless):
    %   n: integer length or order; real, double or single.
    % Outputs:
    %   out: result column vector; input precision.
    % Errors:
    %   ricemath:cheb:<kind name> with C error detail text.
    % Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_cheb_call(nargout, 'chebyshev_points_second', n);
end
