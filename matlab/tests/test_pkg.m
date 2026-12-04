function test_pkg()
    % TEST_PKG  Install and load the archive without checkout paths.
    %   Run through run_tests.
    % Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    scratch = tempname();
    mkdir(scratch);
    old_path = path;
    [prefix, archprefix] = pkg('prefix');
    local_list = pkg('local_list');
    global_list = pkg('global_list');
    cleanup = onCleanup(@() restore_package(scratch, old_path, prefix, archprefix, ...
                                           local_list, global_list));
    addpath(fullfile(root, 'matlab', 'pkg'));
    archive = build_pkg(scratch, which('ricemath_cheb_mex'));
    assert(exist(archive, 'file'), 2);
    pkg('prefix', fullfile(scratch, 'prefix'), fullfile(scratch, 'arch'));
    pkg('local_list', fullfile(scratch, 'local-list'));
    pkg('global_list', fullfile(scratch, 'global-list'));
    pkg('install', '-local', archive);
    rmpath(fullfile(root, 'matlab', 'src'), fullfile(root, 'matlab', 'generated'), ...
           fileparts(which('ricemath_cheb_mex')));
    clear ricemath_cheb_mex;
    pkg('load', 'ricemath-cheb');
    assert(strncmp(which('ricemath_cheb_mex'), scratch, numel(scratch)));
    assert(strncmp(which('ricemath.cheb.eval_series'), scratch, numel(scratch)));
    assert(ricemath.cheb.eval_series([1 2 3], 0.5), 0.5);
    assert(ricemath.cheb.eval_series(single([1 2 3]), single(0.5)), single(0.5));
    pkg('unload', 'ricemath-cheb');
    pkg('uninstall', '-local', 'ricemath-cheb');
end

function restore_package(scratch, old_path, prefix, archprefix, local_list, global_list)
    % Restore process state and remove only the temporary test folder.
    clear ricemath_cheb_mex;
    pkg('prefix', prefix, archprefix);
    pkg('local_list', local_list);
    pkg('global_list', global_list);
    path(old_path);
    if exist(scratch, 'dir')
        rmdir(scratch, 's');
    end
end

%!test
%! % Given a built MEX, when installed in a temporary prefix, then both precisions work.
%! test_pkg();
