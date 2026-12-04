function out = version()
  % VERSION  Version text of the C library.
  %   out = ricemath.cheb.version()
  %
  % Inputs:
  %   none.
  %
  % Outputs:
  %   out: version string.
  %
  % Errors:
  %   none.
  %
  % Copyright (c) 2026 Kevin J. Rice
  out = ricemath_cheb_call('version');
end
