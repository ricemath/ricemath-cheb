//! Regression checks for the Python gate checks. These need only the standard library.
use std::process::Command;

mod tool_present;

fn python(script: &str) {
    if !tool_present::tool_present("python3", "--version") {
        return;
    }
    let output = match Command::new("python3").args(["-I", "-c", script]).output() {
        Ok(result) => result,
        Err(error) => {
            eprintln!("SKIP: python3 cannot start: {error}");
            return;
        }
    };
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn fixture_checks_report_digest_header_and_rows() {
    // Given an invalid fixture, when it is checked, then all three faults keep their order.
    python(
        r"
import hashlib, runpy, tempfile
from pathlib import Path
checker = runpy.run_path('tools/check_fixtures.py')
with tempfile.TemporaryDirectory() as directory:
    root = Path(directory)
    checker['check_file'].__globals__['FIX'] = root
    path = root / 'probe.tsv'
    path.write_text('bad header\ncolumns\nrow\n', encoding='utf-8')
    errors = []
    checker['check_file'](path, 'probe.tsv', 'wrong', '0', errors)
    assert errors == [
        'probe.tsv: sha256 differs from MANIFEST (hand edit, or generator not run)',
        'probe.tsv: first line is not the generator header',
        'probe.tsv: 2 data rows, MANIFEST says 0',
    ], errors
    path.write_text(checker['HEADER'] + 'test\ncolumns\nrow\n', encoding='utf-8')
    errors = []
    checker['check_file'](path, 'probe.tsv', hashlib.sha256(path.read_bytes()).hexdigest(),
                          '1', errors)
    assert errors == [], errors
",
    );
}

#[test]
fn spec_checks_report_missing_keys_and_bad_routes() {
    // Given invalid specs, when checked, then missing keys and invalid routes are reported.
    python(
        r"
import runpy, tempfile
from pathlib import Path
checker = runpy.run_path('tools/check_specs.py')
with tempfile.TemporaryDirectory() as directory:
    root = Path(directory)
    checker['check_spec'].__globals__['ROOT'] = root
    path = root / 'probe.yaml'
    path.write_text('name: probe\n', encoding='utf-8')
    errors = []
    checker['check_spec'](path, {}, {}, errors)
    missing = [key for key in checker['KEYS'] if key != 'name']
    assert errors == [f'probe.yaml: missing keys {missing}'], errors
errors = []
tests = checker['check_validation']('  read: via\n  - route: O\n  test: tests/a.rs\n',
                                    Path('probe.yaml'), errors)
assert tests == ['tests/a.rs'], tests
assert errors == [
    'probe.yaml: each citation with read: via needs a via: line',
    'probe.yaml: needs the routes O, X and P, each with a test',
], errors
",
    );
}

#[test]
fn lint_command_keeps_paths_as_arguments_and_reports_errors() {
    // Given Ruff outcomes, when checked, then arguments stay separate and errors remain visible.
    python(
        r"
import runpy, subprocess
from pathlib import Path
from unittest.mock import patch
module = runpy.run_path('tools/lint/check_lints.py')
checker = module['LintCheck'](Path('.').resolve())
checker.toml = lambda path: {'extend': 'ruff.toml',
                            'lint': {'extend-per-file-ignores': {}}}
filename = 'tools/a;echo probe.py'
with patch.object(module['shutil'], 'which', return_value='/tool/ruff'), \
     patch.object(module['subprocess'], 'run') as run:
    run.return_value = subprocess.CompletedProcess([], 0, '[]', '')
    checker.check_ruff([filename])
    assert checker.faults == [], checker.faults
    args = run.call_args.kwargs
    assert args['args'] == ['/tool/ruff', 'check', '--config', 'tools/lint/ruff.toml',
                            '--output-format', 'json', filename], args
    assert not args.get('shell', False) and args['check'] is False, args
    run.return_value = subprocess.CompletedProcess([], 1, '[]', '')
    checker.check_ruff([filename])
    assert checker.faults == [], checker.faults
    run.return_value = subprocess.CompletedProcess([], 2, '', 'tool error\n')
    checker.check_ruff([filename])
    assert checker.faults == [
        'check_lints: tools/lint/ruff-baseline.toml: ruff failed: tool error'
    ], checker.faults
    checker.faults.clear()
    run.return_value = subprocess.CompletedProcess([], 0, 'invalid json', '')
    checker.check_ruff([filename])
    assert len(checker.faults) == 1 and ': ruff failed:' in checker.faults[0]
",
    );
}
