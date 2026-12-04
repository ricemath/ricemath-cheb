function out = hessenberg_eigenvalues(h, n)
    % HESSENBERG_EIGENVALUES  Chebyshev C library routine.
    %   out = ricemath.cheb.hessenberg_eigenvalues(h, n)
    % Inputs (dimensionless):
    %   h: coefficient or value vector; real, double or single.
    %   n: integer length or order; real, double or single.
    % Outputs:
    %   out: result column vector; input precision.
    % Errors:
    %   ricemath:cheb:<kind name> with C error detail text.
    % Copyright (c) 2026 Kevin J. Rice
    out = ricemath_cheb_call('hessenberg_eigenvalues', h, n);
end
