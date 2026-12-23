function [out, err] = amplitude_phase(re, re_std, im, im_std)
    % AMPLITUDE_PHASE  Chebyshev C library routine.
    %   out = ricemath.cheb.amplitude_phase(re, re_std, im, im_std)
    % Inputs (dimensionless):
    %   re: real array; real, double or single.
    %   re_std: real array; real, double or single.
    %   im: real array; real, double or single.
    %   im_std: real array; real, double or single.
    % Outputs:
    %   out: result column vector; input precision.
    % Errors:
    %   ricemath:cheb:<kind name> with C error detail text.
    % Copyright (c) 2026 Kevin J. Rice
    [out, err] = ricemath_cheb_call(nargout, 'amplitude_phase', re, re_std, im, im_std);
end
