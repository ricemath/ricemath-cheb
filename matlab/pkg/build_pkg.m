function archive = build_pkg(out_dir, mex_file)
    % BUILD_PKG  Make an Octave archive for the current host.
    %   archive = build_pkg(out_dir, mex_file)
    % Inputs: out_dir: external staging folder; mex_file: built MEX path.
    % Output: archive: absolute path of the tar.gz file.
    % Errors: invalid paths, copy failure, or archive failure.
    % Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    root = canonicalize_file_name(root);
    assert(exist(mex_file, 'file') == 3 || exist(mex_file, 'file') == 2, ...
           'mex_file must name a built MEX file');
    mex_file = canonicalize_file_name(mex_file);
    out_dir = resolve_output(out_dir);
    assert(~strcmp(out_dir, root) && ...
           ~strncmp(out_dir, [root filesep], numel(root) + 1), ...
           'out_dir must be outside the source tree');
    if ~exist(out_dir, 'dir')
        [ok, message] = mkdir(out_dir);
        assert(ok, message);
    end
    description = fileread(fullfile(root, 'matlab', 'pkg', 'DESCRIPTION'));
    version = regexp(description, 'Version: ([^\n]+)', 'tokens', 'once');
    name = ['ricemath-cheb-' version{1}];
    stage = tempname(out_dir);
    mkdir(stage);
    cleanup = onCleanup(@() rmdir(stage, 's'));
    package = fullfile(stage, name);
    mkdir(package);
    inst = fullfile(package, 'inst');
    copyfile(fullfile(root, 'matlab', 'src'), inst);
    copyfile(fullfile(root, 'matlab', 'generated', '+ricemath'), ...
             fullfile(inst, '+ricemath'));
    copyfile(mex_file, fullfile(inst, ['ricemath_cheb_mex.' mexext()]));
    copyfile(fullfile(root, 'matlab', 'pkg', 'DESCRIPTION'), package);
    copyfile(fullfile(root, 'LICENSE-MIT'), package);
    copyfile(fullfile(root, 'LICENSE-APACHE'), package);
    copyfile(fullfile(root, 'LICENSE-MIT'), fullfile(package, 'COPYING'));
    write_index(root, fullfile(package, 'INDEX'));
    archive = fullfile(out_dir, [name '.tar.gz']);
    tar(archive, name, stage);
end

function write_index(root, filename)
    % Use the generated export list as the package function index.
    old = pwd;
    restore = onCleanup(@() cd(old));
    cd(root);
    [status, names] = system('python3 -I tools/matlab/gen_mex.py --list');
    assert(status == 0, 'cannot list the generated exports');
    fid = fopen(filename, 'w');
    assert(fid >= 0, 'cannot write INDEX');
    close_file = onCleanup(@() fclose(fid));
    fprintf(fid, 'ricemath-cheb >> Chebyshev series and interpolation\n');
    fprintf(fid, 'Chebyshev functions\n');
    for name = strsplit(strtrim(names), '\n')
        fprintf(fid, ' ricemath.cheb.%s\n', name{1});
    end
end

function resolved = resolve_output(folder)
    % Resolve existing parents before any directory is created.
    folder = make_absolute_filename(folder);
    resolved = canonicalize_file_name(folder);
    if isempty(resolved)
        [parent, name, extension] = fileparts(folder);
        assert(~strcmp(parent, folder), 'cannot resolve out_dir');
        resolved = fullfile(resolve_output(parent), [name extension]);
    end
end
