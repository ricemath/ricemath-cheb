function test_pkg(scratch, archive)
    % TEST_PKG  Install and load the archive in an isolated Octave process.
    %   Run through run_tests. The two-argument form runs the child check.
    % Copyright (c) 2026 Kevin J. Rice
    if nargin == 2
        install_package(scratch, archive);
        return
    end
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    scratch = tempname();
    mkdir(scratch);
    cleanup = onCleanup(@() rmdir(scratch, 's'));
    old_path = path;
    restore = onCleanup(@() path(old_path));
    addpath(fullfile(root, 'matlab', 'pkg'));
    archive = build_pkg(scratch, which('ricemath_cheb_mex'));
    assert(exist(archive, 'file'), 2);
    command = sprintf('addpath(''%s''); test_pkg(''%s'', ''%s'');', ...
                      strrep(fullfile(root, 'matlab', 'tests'), '''', ''''''), ...
                      strrep(scratch, '''', ''''''), strrep(archive, '''', ''''''));
    [status, output] = system(['octave --no-gui --no-window-system --norc --quiet --eval ' ...
                               shell_quote(command)]);
    assert(status == 0, '%s', output);
    assert(exist(archive, 'file'), 2);
end

function install_package(scratch, archive)
    % The child has no checkout paths or package manager state to restore.
    pkg('prefix', fullfile(scratch, 'prefix'), fullfile(scratch, 'arch'));
    pkg('local_list', fullfile(scratch, 'local-list'));
    pkg('global_list', fullfile(scratch, 'global-list'));
    pkg('install', '-local', archive);
    pkg('load', 'ricemath-cheb');
    cleanup = onCleanup(@() pkg('uninstall', '-local', 'ricemath-cheb'));
    assert(strncmp(which('ricemath_cheb_mex'), scratch, numel(scratch)));
    assert(strncmp(which('ricemath.cheb.eval_series'), scratch, numel(scratch)));
    assert(ricemath.cheb.eval_series([1 2 3], 0.5), 0.5);
    assert(ricemath.cheb.eval_series(single([1 2 3]), single(0.5)), single(0.5));
    pkg('unload', 'ricemath-cheb');
end

function text = shell_quote(text)
    % Protect paths and Octave expressions passed to the POSIX shell.
    text = ['''' strrep(text, '''', '''"''"''') ''''];
end

%!test
%! % Given a built MEX, when installed in a temporary prefix, then both precisions work.
%! test_pkg();
