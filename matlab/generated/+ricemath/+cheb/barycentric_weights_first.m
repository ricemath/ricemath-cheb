function [out, err] = barycentric_weights_first(n)
    % BARYCENTRIC_WEIGHTS_FIRST  Chebyshev C library routine.
    %   out = ricemath.cheb.barycentric_weights_first(n)
    % Inputs (dimensionless):
    %   n: integer length or order; real, double or single.
    % Outputs:
    %   out: result column vector; input precision.
    % Errors:
    %   ricemath:cheb:<kind name> with C error detail text.
    % Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_cheb_call(nargout, 'barycentric_weights_first', n);
end
