function test_docs(text)
    % TEST_DOCS  Check the script, output lines, and public API table.
    %   test_docs() reads the document; test_docs(text) checks supplied text.
    % Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    if nargin == 0
        text = fileread(fullfile(root, 'docs', 'matlab.md'));
    end
    script = fileread(fullfile(root, 'matlab', 'examples', 'example.m'));
    block = regexp(text, '```matlab\n([\s\S]*?)```', 'tokens', 'once');
    assert(~isempty(block), 'missing example script block');
    assert(block{1}, script, 'document script differs from example.m');
    marker = '<!-- expected output of matlab/examples/example.m -->';
    block = regexp(text, [marker '\s*```text\n([\s\S]*?)```'], 'tokens', 'once');
    assert(~isempty(block), 'missing expected output block');
    actual = evalc(script);
    expected = strsplit(block{1}, '\n', 'collapsedelimiters', false);
    actual = strsplit(actual, '\n', 'collapsedelimiters', false);
    for k = 1:max(numel(actual), numel(expected))
        assert(k <= numel(actual) && k <= numel(expected), 'output line %d is missing', k);
        assert(strcmp(actual{k}, expected{k}), 'output line %d differs', k);
    end
    pairs = regexp(text, '```matlab\n([\s\S]*?)```\s*```text\n([\s\S]*?)```', 'tokens');
    assert(numel(pairs) >= 30, 'too few example pairs in the document');
    for k = 1:numel(pairs)
        actual = evalc(pairs{k}{1});
        assert(strcmp(actual, pairs{k}{2}), 'example %d differs: %s', k, pairs{k}{1});
    end
    old = pwd;
    restore = onCleanup(@() cd(old));
    cd(root);
    [status, names] = system('python3 -I tools/matlab/gen_mex.py --list');
    assert(status, 0);
    for name = strsplit(strtrim(names), '\n')
        assert(~isempty(strfind(text, ['ricemath.cheb.' name{1} '('])), ...
               'API table is missing %s', name{1});
    end
end

%!test
%! % Given the document, when checked, then script, output, and API agree.
%! test_docs();

%!test
%! % Given a changed output line, when checked, then the error names line 1.
%! root = fileparts(fileparts(fileparts(which('test_docs'))));
%! text = fileread(fullfile(root, 'docs', 'matlab.md'));
%! text = strrep(text, 'value: 0.5', 'value: changed');
%! try
%!   test_docs(text);
%!   error('test:missing', 'changed output was accepted');
%! catch err
%!   assert(~isempty(strfind(err.message, 'output line 1 differs')));
%! end
