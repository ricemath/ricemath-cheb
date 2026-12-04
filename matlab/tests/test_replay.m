function test_replay()
    % TEST_REPLAY  Compare every native R record through a public wrapper.
    %   Run through run_tests with RICEMATH_CHEB_RESULTS set.
    % Copyright (c) 2026 Kevin J. Rice
    path = getenv('RICEMATH_CHEB_RESULTS');
    assert(~isempty(path), 'RICEMATH_CHEB_RESULTS must name the native results file');
    lines = strsplit(strtrim(fileread(path)), '\n');
    failures = {};
    seen = {};
    count = 0;
    counts = [0 0];
    ending = false;
    for k = 1:numel(lines)
        if strncmp(lines{k}, 'END ', 4)
            assert(~ending && k == numel(lines), 'END must occur once, at the end');
            assert(count, str2double(lines{k}(5:end)));
            ending = true;
            continue
        end
        f = strsplit(lines{k}, '\t', 'collapsedelimiters', false);
        assert(numel(f), 9);
        assert(f{1}, 'R');
        assert(any(strcmp(f{2}, {'f64', 'f32'})));
        count = count + 1;
        counts(1 + strcmp(f{2}, 'f32')) = counts(1 + strcmp(f{2}, 'f32')) + 1;
        seen{end + 1} = [f{2} ':' f{3}];
        try
            replay_record(f);
        catch err
            failures{end + 1} = sprintf('line %d %s %s: %s', k, f{3}, f{4}, err.message);
        end
    end
    assert(ending, 'missing END');
    names = {'chebyshev_points_first', 'chebyshev_points_second', 'eval_series', ...
             'eval_series_on', 'values_to_coeffs', 'coeffs_to_values', ...
             'values_first_to_coeffs', 'coeffs_to_values_first', ...
             'barycentric_weights_first', 'barycentric_weights_second', ...
             'barycentric_eval', 'barycentric_eval_first', 'derivative', 'integral', ...
             'definite_integral', 'series_add', 'series_multiply', ...
             'hessenberg_eigenvalues', 'roots', 'from_fn', 'from_fn_adaptive', ...
             'series_multiply_x', 'series_from_monomial'};
    for precision = {'f64', 'f32'}
        for name = names
            assert(any(strcmp(seen, [precision{1} ':' name{1}])), ...
                   ['no R line: ' precision{1} ' ' name{1}]);
        end
    end
    fprintf('MATLAB replay: %d lines (f64 %d, f32 %d), %d differences\n', ...
            count, counts(1), counts(2), numel(failures));
    for k = 1:min(10, numel(failures))
        fprintf('%s\n', failures{k});
    end
    assert(isempty(failures), '%d replay differences', numel(failures));
end

function replay_record(f)
    % Decode the native argument order into the public wrapper arguments.
    a = decode(f{6});
    if strcmp(f{2}, 'f32')
        a = single(a);
    end
    name = f{3};
    switch name
        case {'eval_series', 'barycentric_eval', 'barycentric_eval_first'}
            args = {a(2:end), a(1)};
        case 'eval_series_on'
            args = {a(1:2), a(4:end), a(3)};
        case {'derivative', 'integral', 'definite_integral', 'roots'}
            args = {a(1:2), a(3:end)};
        case 'series_add'
            n = double(a(1));
            args = {a(2:1 + n), a(2 + n:end)};
        case 'series_multiply'
            n = double(a(2));
            args = {a(3:2 + n), a(3 + n:end), double(a(1))};
        case 'hessenberg_eigenvalues'
            args = {a(2:end), double(a(1))};
        case 'from_fn'
            args = {sample_function(f{5}), a(1:2), double(a(3))};
        case 'from_fn_adaptive'
            args = {sample_function(f{5}), a(1:2), a(3), double(a(4)), double(a(5))};
        otherwise
            args = {a};
    end
    fun = str2func(['ricemath.cheb.' name]);
    [out, err] = fun(args{:});
    wanted = str2double(f{7});
    if isempty(err)
        assert(wanted, 0);
        if strcmp(name, 'hessenberg_eigenvalues')
            out = [real(out); imag(out)];
        end
        want = decode(f{8});
        assert(typecast(double(out(:)), 'uint64'), typecast(want(:), 'uint64'));
        assert(f{9}, '-');
    else
        % Native records carry the core kind; C codes also carry the position.
        assert(mod(err.status, 256), wanted);
        field = f{9};
        if strcmp(field, '-')
            field = '';
        end
        assert(err.field, field);
        assert(isempty(out));
    end
end

function values = decode(text)
    % A dash means no values. It is never a hexadecimal number.
    values = [];
    if ~isempty(text) && ~strcmp(text, '-')
        words = strsplit(text, ',');
        assert(all(cellfun(@(s) numel(s) == 16, words)), 'bad hexadecimal value');
        values = hex2num(char(words)).';
    end
end

function fun = sample_function(name)
    % Keep the operation order of the native fixture functions.
    switch name
        case 'const3'
            fun = @(t) t * 0 + 3;
        case 'line'
            fun = @(t) 2 * t - 1;
        case 'poly5'
            fun = @(t) ((t * t - 2) * t * t + 0.5) * t;
        case 'exp'
            fun = @exp;
        case 'runge'
            fun = @(t) 1 / (1 + 25 * t * t);
        case 'nearpole'
            fun = @(t) 1 / (1.0625 - t);
        case 'abs'
            fun = @abs;
        case 'osc'
            fun = @(t) sin(6 * t);
        case 'nan'
            fun = @(t) NaN;
        otherwise
            error('test:callback', 'unknown fixture callback %s', name);
    end
end

%!test
%! test_replay();
%!test
%! saved = getenv('RICEMATH_CHEB_RESULTS');
%! unwind_protect
%!   setenv('RICEMATH_CHEB_RESULTS', '');
%!   try
%!     test_replay();
%!     error('test:missing', 'expected unset variable error');
%!   catch err
%!     assert(~isempty(strfind(err.message, 'RICEMATH_CHEB_RESULTS')));
%!   end
%! unwind_protect_cleanup
%!   setenv('RICEMATH_CHEB_RESULTS', saved);
%! end
