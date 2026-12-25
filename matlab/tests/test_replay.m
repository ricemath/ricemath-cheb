function test_replay()
    % TEST_REPLAY  Compare every native R record through a public wrapper.
    %   Run through run_tests with RICEMATH_CHEB_RESULTS set.
    % Copyright (c) 2026 Kevin J. Rice
    started = tic;
    minimax_reference();
    path = getenv('RICEMATH_CHEB_RESULTS');
    assert(~isempty(path), 'RICEMATH_CHEB_RESULTS must name the native results file');
    lines = strsplit(strtrim(fileread(path)), '\n');
    [status, text] = system('target/debug/examples/fixture_results --matlab-samples');
    assert(status, 0, 'native callback sample producer failed');
    samples = sample_functions(text);
    [status, text] = system(['target/debug/examples/fixture_results --matlab-details; ' ...
                             'target/debug/examples/fixture_results ' ...
                             '--matlab-details --uncertainty-cases']);
    assert(status, 0, 'native error detail producer failed');
    details = strsplit(strtrim(text), '\n');
    assert(numel(details), numel(lines) - 2);
    failures = {};
    seen = {};
    count = 0;
    counts = [0 0];
    ending = false;
    segment = 0;
    for k = 1:numel(lines)
        if strncmp(lines{k}, 'END ', 4)
            assert(segment, str2double(lines{k}(5:end)));
            segment = 0;
            ending = true;
            continue
        end
        ending = false;
        segment = segment + 1;
        f = strsplit(lines{k}, '\t', 'collapsedelimiters', false);
        assert(numel(f), 9);
        assert(f{1}, 'R');
        assert(any(strcmp(f{2}, {'f64', 'f32'})));
        count = count + 1;
        counts(1 + strcmp(f{2}, 'f32')) = counts(1 + strcmp(f{2}, 'f32')) + 1;
        seen{end + 1} = [f{2} ':' f{3}];
        try
            replay_record(f, samples, details{count});
        catch err
            failures{end + 1} = sprintf('line %d %s %s: %s', k, f{3}, f{4}, err.message);
        end
    end
    assert(ending, 'missing END');
    names = ricemath_cheb_mex('functions');
    for precision = {'f64', 'f32'}
        for name = names
            % The minimax functions have their own reference file, tests/data/remez.tsv,
            % and minimax_work_len gives a length: no record in the results file.
            if strncmp(name{1}, 'minimax', 7)
                continue
            end
            if ~any(strcmp(seen, [precision{1} ':' name{1}]))
                failures{end + 1} = ['no R line: ' precision{1} ' ' name{1}];
            end
        end
    end
    fprintf('MATLAB replay: %d lines (f64 %d, f32 %d), %d differences, %.3f seconds\n', ...
            count, counts(1), counts(2), numel(failures), toc(started));
    for k = 1:min(10, numel(failures))
        fprintf('%s\n', failures{k});
    end
    assert(isempty(failures), '%d replay differences', numel(failures));
end

function replay_record(f, samples, detail)
    % Decode the native argument order into the public wrapper arguments.
    a = decode(f{6});
    if strcmp(f{2}, 'f32')
        a = single(a);
    end
    name = f{3};
    switch name
        case {'eval_series', 'barycentric_eval', 'barycentric_eval_first', ...
              'barycentric_derivative', 'barycentric_derivative_first'}
            args = {a(2:end), a(1)};
        case 'eval_series_on'
            args = {a(1:2), a(4:end), a(3)};
        case {'derivative', 'integral', 'definite_integral', 'roots', 'series_extrema'}
            args = {a(1:2), a(3:end)};
        case 'series_add'
            n = double(a(1));
            args = {a(2:1 + n), a(2 + n:end)};
        case {'series_multiply', 'series_quotient', 'series_compose'}
            n = double(a(2));
            args = {a(3:2 + n), a(3 + n:end), double(a(1))};
        case {'derivative_at', 'derivative_n'}
            args = {a(1:2), a(4:end), a(3)};
        case 'integral_between'
            args = {a(1:2), a(5:end), a(3), a(4)};
        case 'hessenberg_eigenvalues'
            args = {a(2:end), double(a(1))};
        case 'from_fn'
            args = {sample_function(f{5}, f{2}, samples), a(1:2), double(a(3))};
        case 'from_fn_adaptive'
            args = {sample_function(f{5}, f{2}, samples), a(1:2), a(3), double(a(4)), double(a(5))};
        otherwise
            args = uncertainty_arguments(name, a);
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
        assert(isequal(typecast(double(out(:)), 'uint64'), ...
                       typecast(want(:), 'uint64')), 'result bits differ');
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
        check_detail(err, detail);
    end
end

function args = uncertainty_arguments(name, a)
    % Decode uncertainty columns separately from the older argument layouts.
    switch name
        case {'values_to_coeffs_u', 'coeffs_to_values_u'}
            n = double(a(1));
            args = {a(2:1 + n), a(2 + n:end)};
        case 'eval_series_u'
            n = double(a(2));
            args = {a(3:2 + n), a(3 + n:end), a(1)};
        case 'amplitude_phase'
            args = {a(1), a(2), a(3), a(4)};
        otherwise
            args = {a};
    end
end

function check_detail(err, text)
    % Compare all C detail members with the independently mapped core error.
    fields = strsplit(text, '\t', 'collapsedelimiters', false);
    assert(numel(fields), 6);
    assert(err.status, str2double(fields{1}));
    assert(err.code, err.status);
    assert(err.position, floor(err.status / 256) - 1);
    assert(err.set, str2double(fields{2}));
    assert(err.reason, fields{5});
    assert(err.message, fields{6});
    names = {'expected', 'found', 'index', 'expected_value', 'found_value'};
    for k = 1:numel(names)
        present = bitand(err.set, 2^(k - 1)) ~= 0;
        assert(isfield(err, names{k}), present);
        if present
            assert(err.(names{k}), uint64(str2double(fields{k + 2})));
        end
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

function samples = sample_functions(text)
    % Decode each native sample once, then share it across fixture calls.
    columns = textscan(text, '%d %d %s %s');
    inputs = hex2num(char(columns{3}));
    outputs = hex2num(char(columns{4}));
    samples = cell(2, 9);
    for precision = 0:1
        for index = 0:8
            rows = columns{1} == precision & columns{2} == index;
            keys = typecast(inputs(rows), 'uint64');
            values = outputs(rows);
            samples{precision + 1, index + 1} = @(t) lookup_sample(t, keys, values);
        end
    end
end

function fun = sample_function(name, precision, samples)
    % Use native sample bits; only the C library computes the wrapper result.
    names = {'const3', 'line', 'poly5', 'exp', 'runge', 'nearpole', 'abs', 'osc', 'nan'};
    index = find(strcmp(names, name));
    assert(isscalar(index), 'unknown fixture callback');
    fun = samples{1 + strcmp(precision, 'f32'), index};
end

function y = lookup_sample(t, keys, outputs)
    % Reject an unexpected point instead of substituting a nearby sample.
    at = find(keys == typecast(double(t), 'uint64'));
    assert(isscalar(at), 'native callback sample is missing');
    y = cast(outputs(at), class(t));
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

function minimax_reference()
    % Compare minimax with tests/data/remez.tsv, read in place, within the Rust tolerance.
    here = fileparts(mfilename('fullpath'));
    path = fullfile(here, '..', '..', 'tests', 'data', 'remez.tsv');
    lines = strsplit(strtrim(fileread(path)), '\n');
    rows = 0;
    for k = 1:numel(lines)
        if strncmp(lines{k}, '#', 1)
            continue
        end
        f = strsplit(lines{k}, '\t', 'collapsedelimiters', false);
        interval = [bound(f{2}), bound(f{3})];
        degree = str2double(f{4});
        wanted = str2double(f{5});
        want = [];
        if numel(f) > 5 && ~isempty(f{6})
            want = str2double(strsplit(f{6}, ','));
        end
        p = degree + 1;
        switch f{1}
            case 'exp_rel'
                [r, err] = ricemath.cheb.minimax_weighted(@exp, @(x) exp(-x), interval, ...
                                                          1e-8, 60, degree);
            case 'exp'
                [r, err] = ricemath.cheb.minimax(@exp, interval, 1e-8, 60, degree);
            case 'sin'
                [r, err] = ricemath.cheb.minimax(@sin, interval, 1e-8, 60, degree);
            case 'abs'
                [r, err] = ricemath.cheb.minimax(@abs, interval, 1e-8, 60, degree);
            otherwise
                [r, err] = ricemath.cheb.minimax(@(x) x^p, interval, 1e-8, 60, degree);
        end
        assert(isempty(err), 'minimax failed on %s', lines{k});
        slack = 1e-8 * wanted + 5e-14;
        assert(r.levelled_error <= wanted + slack && r.max_error >= wanted - slack, lines{k});
        assert(abs(r.levelled_error - wanted) <= 2e-8 * wanted + 5e-14, lines{k});
        if ~isempty(want)
            assert(all(abs(r.coeffs(:).' - want) <= 1e-7 * wanted + 5e-14), lines{k});
        end
        rows = rows + 1;
    end
    assert(rows, 29);
end

function x = bound(text)
    % The file writes the bound pi/2 as a word.
    if strcmp(text, 'pi/2')
        x = pi / 2;
    else
        x = str2double(text);
    end
end

%!test
%! % Invalid input returns the C status and detail; a callback error does not cross the C call.
%! [r, err] = ricemath.cheb.minimax(@exp, [-1 1], 0, 60, 3);
%! assert(isempty(r)); assert(err.kind_name, 'invalid_input'); assert(err.field, 'tol');
%! [r, err] = ricemath.cheb.minimax_weighted(@exp, @(x) -1, [-1 1], 1e-8, 60, 3);
%! assert(isempty(r)); assert(err.status ~= 0);
%! [r, err] = ricemath.cheb.minimax(@exp, [-1 1], 1e-8, 60, 51);
%! assert(isempty(r)); assert(err.kind_name, 'too_large');
%! try
%!   ricemath.cheb.minimax(@(x) error('user:cb', 'failed'), [-1 1], 1e-8, 60, 3);
%!   assert(false);
%! catch e
%!   assert(e.identifier, 'user:cb');
%! end
%! try
%!   ricemath.cheb.minimax_weighted(@exp, @(x) error('user:wcb', 'failed'), [-1 1], 1e-8, 60, 3);
%!   assert(false);
%! catch e
%!   assert(e.identifier, 'user:wcb');
%! end
