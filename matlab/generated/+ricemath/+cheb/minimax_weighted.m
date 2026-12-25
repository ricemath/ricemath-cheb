function [out, err] = minimax_weighted(f, w, interval, tol, max_iter)
    % MINIMAX_WEIGHTED  Chebyshev C library routine.
    %   out = ricemath.cheb.minimax_weighted(f, w, interval, tol, max_iter)
    % Inputs (dimensionless):
    %   f: function handle; real, double or single.
    %   w: function handle; real, double or single.
    %   interval: interval as [a b]; real, double or single.
    %   tol: real array; real, double or single.
    %   max_iter: integer length or order; real, double or single.
    % Outputs:
    %   out: result column vector; input precision.
    % Errors:
    %   ricemath:cheb:<kind name> with C error detail text.
    % Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_cheb_call(nargout, 'minimax_weighted', f, w, interval, tol, max_iter);
end
