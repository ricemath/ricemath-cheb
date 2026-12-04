function [out, err] = fejer_weights(n)
    % FEJER_WEIGHTS  Chebyshev C library routine.
    %   out = ricemath.cheb.fejer_weights(n)
    % Inputs (dimensionless):
    %   n: integer length or order; real, double or single.
    % Outputs:
    %   out: result column vector; input precision.
    % Errors:
    %   ricemath:cheb:<kind name> with C error detail text.
    % Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_cheb_call(nargout, 'fejer_weights', n);
end
