function [out, err] = coeffs_to_values_u(coeffs, std_dev)
    % COEFFS_TO_VALUES_U  Chebyshev C library routine.
    %   out = ricemath.cheb.coeffs_to_values_u(coeffs, std_dev)
    % Inputs (dimensionless):
    %   coeffs: coefficient or value vector; real, double or single.
    %   std_dev: coefficient or value vector; real, double or single.
    % Outputs:
    %   out: result column vector; input precision.
    % Errors:
    %   ricemath:cheb:<kind name> with C error detail text.
    % Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_cheb_call(nargout, 'coeffs_to_values_u', coeffs, std_dev);
end
