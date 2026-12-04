function [out, err] = version()
    % VERSION  Chebyshev C library routine.
    %   out = ricemath.cheb.version()
    % Inputs (dimensionless):
    %   none.
    % Outputs:
    %   out: version string.
    % Errors:
    %   ricemath:cheb:<kind name> with C error detail text.
    % Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_cheb_call(nargout, 'version');
end
