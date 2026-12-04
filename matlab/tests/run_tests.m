function nfail = run_tests()
    % RUN_TESTS  Run the %!test blocks of every matlab/tests/test_*.m file.
    %   nfail = run_tests()
    %
    % Outputs:
    %   nfail: number of failed test blocks.
    %
    % Copyright (c) 2026 Kevin J. Rice
    here = fileparts(mfilename('fullpath'));
    files = dir(fullfile(here, 'test_*.m'));
    nfail = 0;
    for k = 1:numel(files)
        [n, nmax] = test(fullfile(here, files(k).name), 'quiet');
        nfail = nfail + (nmax - n);
    end
    printf('run_tests: %d failed\n', nfail);
end
