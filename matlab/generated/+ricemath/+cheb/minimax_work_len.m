function [out, err] = minimax_work_len(degree)
    % MINIMAX_WORK_LEN  Chebyshev C library routine.
    %   out = ricemath.cheb.minimax_work_len(degree)
    % Inputs (dimensionless):
    %   degree: integer length or order; real, double or single.
    % Outputs:
    %   out: result column vector; input precision.
    % Errors:
    %   ricemath:cheb:<kind name> with C error detail text.
    % Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_cheb_call(nargout, 'minimax_work_len', degree);
end
