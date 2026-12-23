function [out, err] = fast_work_len(n)
    % FAST_WORK_LEN  Chebyshev C library routine.
    %   out = ricemath.cheb.fast_work_len(n)
    % Inputs (dimensionless):
    %   n: integer length or order; real, double or single.
    % Outputs:
    %   out: result column vector; input precision.
    % Errors:
    %   ricemath:cheb:<kind name> with C error detail text.
    % Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_cheb_call(nargout, 'fast_work_len', n);
end
