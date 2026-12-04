function varargout = ricemath_cheb_call(name, varargin)
    % RICEMATH_CHEB_CALL  Call one function of the MEX gateway by name.
    %   out = ricemath_cheb_call(name, arg1, arg2, ...)
    % Inputs:
    %   name: function name, char; the other arguments follow the C argument order.
    % Outputs:
    %   out: result of the gateway call.
    % Errors:
    %   ricemath:cheb:<kind name> from the C status, ricemath:cheb:bad_argument for a bad call.
    % Copyright (c) 2026 Kevin J. Rice
    check = @() [];
    if ~isempty(varargin) && isa(varargin{1}, 'function_handle')
        [varargin{1}, check] = ricemath_cheb_guard(varargin{1});
    end
    try
        [varargout{1:max(nargout, 1)}] = ricemath_cheb_mex(name, varargin{:});
    catch err
        check();
        rethrow(err);
    end
    check();
end
