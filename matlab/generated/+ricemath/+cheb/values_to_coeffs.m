function out = values_to_coeffs(values)
    % VALUES_TO_COEFFS  Chebyshev C library routine.
    %   out = ricemath.cheb.values_to_coeffs(values)
    % Inputs (dimensionless):
    %   values: coefficient or value vector; real, double or single.
    % Outputs:
    %   out: result column vector; input precision.
    % Errors:
    %   ricemath:cheb:<kind name> with C error detail text.
    % Copyright (c) 2026 Kevin J. Rice
    out = ricemath_cheb_call('values_to_coeffs', values);
end
