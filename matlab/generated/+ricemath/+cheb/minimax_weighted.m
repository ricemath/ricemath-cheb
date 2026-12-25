function [out, err] = minimax_weighted(f, w, interval, tol, max_iter, degree)
    % MINIMAX_WEIGHTED  Chebyshev C library routine.
    %   out = ricemath.cheb.minimax_weighted(f, w, interval, tol, max_iter, degree)
    % Inputs (dimensionless):
    %   f: function handle; real, double or single.
    %   w: function handle; real, double or single.
    %   interval: interval as [a b]; real, double or single.
    %   tol: real array; real, double or single.
    %   max_iter: integer length or order; real, double or single.
    %   degree: integer length or order; real, double or single.
    % Outputs:
    %   out: struct with coeffs (column), levelled_error, max_error, iterations
    %      and status (0 converged, 1 rounding limit); input precision.
    % Errors:
    %   ricemath:cheb:<kind name> with C error detail text.
    % Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_cheb_call(nargout, 'minimax_weighted', f, w, interval, tol, max_iter, degree);
    if isempty(err)
        k = degree + 1;
        out = struct('coeffs', out(1:k), 'levelled_error', out(k + 1), ...
                     'max_error', out(k + 2), 'iterations', out(k + 3), 'status', out(k + 4));
    end
end
