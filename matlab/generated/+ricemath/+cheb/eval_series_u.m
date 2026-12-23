function [out, err] = eval_series_u(coeffs, std_dev, x)
    % EVAL_SERIES_U  Chebyshev C library routine.
    %   out = ricemath.cheb.eval_series_u(coeffs, std_dev, x)
    % Inputs (dimensionless):
    %   coeffs: coefficient or value vector; real, double or single.
    %   std_dev: coefficient or value vector; real, double or single.
    %   x: real array; real, double or single.
    % Outputs:
    %   out: result column vector; input precision.
    % Errors:
    %   ricemath:cheb:<kind name> with C error detail text.
    % Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_cheb_call(nargout, 'eval_series_u', coeffs, std_dev, x);
end
