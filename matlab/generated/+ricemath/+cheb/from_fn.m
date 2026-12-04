function [out, err] = from_fn(f, interval, n)
    % FROM_FN  Chebyshev C library routine.
    %   out = ricemath.cheb.from_fn(f, interval, n)
    % Inputs (dimensionless):
    %   f: function handle; real, double or single.
    %   interval: interval as [a b]; real, double or single.
    %   n: integer length or order; real, double or single.
    % Outputs:
    %   out: result column vector; input precision.
    % Errors:
    %   ricemath:cheb:<kind name> with C error detail text.
    % Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_cheb_call(nargout, 'from_fn', f, interval, n);
end
