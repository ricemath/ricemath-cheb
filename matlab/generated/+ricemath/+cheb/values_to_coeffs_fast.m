function [out, err] = values_to_coeffs_fast(values)
    % VALUES_TO_COEFFS_FAST  Chebyshev C library routine.
    %   out = ricemath.cheb.values_to_coeffs_fast(values)
    % Inputs (dimensionless):
    %   values: coefficient or value vector; real, double or single.
    % Outputs:
    %   out: result column vector; input precision.
    % Errors:
    %   ricemath:cheb:<kind name> with C error detail text.
    % Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_cheb_call(nargout, 'values_to_coeffs_fast', values);
end
