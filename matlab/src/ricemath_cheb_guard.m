function [guarded, check] = ricemath_cheb_guard(f)
    % RICEMATH_CHEB_GUARD  Keep a callback error until the C call returns.
    %   [guarded, check] = ricemath_cheb_guard(f)
    % Inputs:
    %   f: user function handle.
    % Outputs:
    %   guarded: callback that returns NaN after an error.
    %   check: function that rethrows the saved error.
    % Copyright (c) 2026 Kevin J. Rice
    saved = [];
    guarded = @sample;
    check = @finish;

    function y = sample(x) % mh:ignore_style -- local callback closure
        y = NaN;
        if ~isempty(saved)
            return
        end
        try
            y = f(x);
            if ~isnumeric(y) || ~isreal(y) || ~isscalar(y) || issparse(y)
                error('ricemath:cheb:callback', 'callback must return a real numeric scalar');
            end
        catch err
            saved = err;
            y = NaN;
        end
    end

    function finish() % mh:ignore_style -- local error check closure
        if ~isempty(saved)
            rethrow(saved);
        end
    end

end
