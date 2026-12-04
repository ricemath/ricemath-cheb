function out = barycentric_eval(values, x)
    % BARYCENTRIC_EVAL  Chebyshev C library routine.
    %   out = ricemath.cheb.barycentric_eval(values, x)
    %
    % Inputs (dimensionless):
    %   values: coefficient or value vector; real, double or single.
    %   x: real array; real, double or single.
    %
    % Outputs:
    %   out: result; input shape and precision.
    %
    % Errors:
    %   ricemath:cheb:<kind name> with C error detail text.
    %
    % Copyright (c) 2026 Kevin J. Rice
    out = ricemath_cheb_call('barycentric_eval', values, x);
end
