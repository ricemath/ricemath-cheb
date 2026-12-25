function [out, err] = ricemath_cheb_call(nout, name, varargin)
    % RICEMATH_CHEB_CALL  Call the gateway and format the core error.
    %   [out, err] = ricemath_cheb_call(nout, name, args...)
    % Inputs:
    %   nout: output count of the public wrapper; name: C routine name.
    % Outputs:
    %   out: result, or []; err: C detail with message, or [] on success.
    % Errors:
    %   ricemath:cheb:<kind name> when nout is less than two.
    % Copyright (c) 2026 Kevin J. Rice
    checks = {};
    for k = 1:numel(varargin)
        if isa(varargin{k}, 'function_handle')
            [varargin{k}, checks{end + 1}] = ricemath_cheb_guard(varargin{k});
        end
    end
    try
        [out, err] = ricemath_cheb_mex(name, varargin{:});
    catch thrown
        run_checks(checks);
        rethrow(thrown);
    end
    run_checks(checks);
    if ~isempty(err)
        err.message = error_message(err);
        if nout < 2
            error(['ricemath:cheb:' err.kind_name], '%s', err.message);
        end
    end
end

function run_checks(checks)
    % Rethrow the first callback error that the guards kept.
    for k = 1:numel(checks)
        checks{k}();
    end
end

function message = error_message(err)
    % Format the words used by core::fmt::Display for Error.
    switch mod(err.status, 256)
        case 1
            message = sprintf('invalid input %s: %s', err.field, err.reason);
        case 2
            message = sprintf('%s = %u is above the limit %u', ...
                              err.field, err.found, err.expected);
        case {3, 4}
            message = sprintf('slice %s has length %u, it must have length %u', ...
                              err.field, err.found, err.expected);
            if mod(err.status, 256) == 4
                message = [message ' or more'];
            end
        case 5
            message = sprintf('slice %s is empty', err.field);
        case 6
            message = ['no convergence: ' err.reason];
        otherwise
            message = [err.kind_name ': ' err.reason];
    end
end
