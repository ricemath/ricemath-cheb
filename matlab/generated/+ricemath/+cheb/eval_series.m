function out = eval_series(coeffs, x)
    % EVAL_SERIES  Chebyshev C library routine.
    %   out = ricemath.cheb.eval_series(coeffs, x)
    %
    % Inputs (dimensionless):
    %   coeffs: coefficient or value vector; real, double or single.
    %   x: real array; real, double or single.
    %
    % Outputs:
    %   out: result; input shape and precision.
    %
    % Errors:
    %   ricemath:cheb:<kind name> with C error detail text.
    %
    % Copyright (c) 2026 Kevin J. Rice
    out = ricemath_cheb_call('eval_series', coeffs, x);
end
