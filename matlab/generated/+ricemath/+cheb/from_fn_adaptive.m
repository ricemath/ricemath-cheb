function [out, err] = from_fn_adaptive(f, interval, tol, n, varargin)
    % FROM_FN_ADAPTIVE  Chebyshev C library routine.
    %   out = ricemath.cheb.from_fn_adaptive(f, interval, tol, n)
    % Inputs (dimensionless):
    %   f: function handle; real, double or single.
    %   interval: interval as [a b]; real, double or single.
    %   tol: real array; real, double or single.
    %   n: integer length or order; real, double or single.
    % Outputs:
    %   out: result column vector; input precision.
    % Errors:
    %   ricemath:cheb:<kind name> with C error detail text.
    % Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_cheb_call(nargout, 'from_fn_adaptive', f, interval, tol, n, varargin{:});
end
