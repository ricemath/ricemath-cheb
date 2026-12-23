function [out, err] = values_first_to_coeffs_fast(values)
    % VALUES_FIRST_TO_COEFFS_FAST  Chebyshev C library routine.
    %   out = ricemath.cheb.values_first_to_coeffs_fast(values)
    % Inputs (dimensionless):
    %   values: coefficient or value vector; real, double or single.
    % Outputs:
    %   out: result column vector; input precision.
    % Errors:
    %   ricemath:cheb:<kind name> with C error detail text.
    % Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_cheb_call(nargout, 'values_first_to_coeffs_fast', values);
end
