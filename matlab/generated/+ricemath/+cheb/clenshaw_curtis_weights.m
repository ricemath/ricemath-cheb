function [out, err] = clenshaw_curtis_weights(n)
    % CLENSHAW_CURTIS_WEIGHTS  Chebyshev C library routine.
    %   out = ricemath.cheb.clenshaw_curtis_weights(n)
    % Inputs (dimensionless):
    %   n: integer length or order; real, double or single.
    % Outputs:
    %   out: result column vector; input precision.
    % Errors:
    %   ricemath:cheb:<kind name> with C error detail text.
    % Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_cheb_call(nargout, 'clenshaw_curtis_weights', n);
end
