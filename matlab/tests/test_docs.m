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
    assert(strcmp(block{1}, script), 'document script differs from example.m');
    pairs = regexp(text, '```matlab\n([\s\S]*?)```\s*(?:<!--[^>]*-->\s*)?```text\n([\s\S]*?)```', 'tokens');
    assert(numel(pairs) >= 36, 'the page must show an example for every function');
    for k = 1:numel(pairs)
        check_block(pairs{k}{1}, pairs{k}{2}, k);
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

function check_block(code, expected_text, number)
    % CHECK_BLOCK  Run one example block and compare its output with the page.
    actual = strsplit(evalc(code), '\n', 'collapsedelimiters', false);
    expected = strsplit(expected_text, '\n', 'collapsedelimiters', false);
    for k = 1:max(numel(actual), numel(expected))
        assert(k <= numel(actual) && k <= numel(expected), 'example %d: output line %d is missing', number, k);
        assert(strcmp(actual{k}, expected{k}), 'example %d: output line %d differs', number, k);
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
