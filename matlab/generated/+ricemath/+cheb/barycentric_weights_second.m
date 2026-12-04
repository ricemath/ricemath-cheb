function out = barycentric_weights_second(n)
    % BARYCENTRIC_WEIGHTS_SECOND  Chebyshev C library routine.
    %   out = ricemath.cheb.barycentric_weights_second(n)
    % Inputs (dimensionless):
    %   n: integer length or order; real, double or single.
    % Outputs:
    %   out: result column vector; input precision.
    % Errors:
    %   ricemath:cheb:<kind name> with C error detail text.
    % Copyright (c) 2026 Kevin J. Rice
    out = ricemath_cheb_call('barycentric_weights_second', n);
end
