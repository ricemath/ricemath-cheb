Continue the retained MATLAB gateway implementation.
Reduce authored lines to the 400-line budget without changing behavior.
Check retained Perl lint findings and run the project gate.
Keep generated files in sync and preserve the acceptance tests.
Shared wrapper help and C precision conversion; generator ruff check passes. Run MATLAB gate steps next.
Focused lint found one required blank after the MATLAB test function; restored it. Added third-module bit check.
Full gate reached Go lint, then hit a read-only external cache. Retry with XDG_CACHE_HOME under target; split C conversion to meet complexity lint.
Generator mutation check rejects a changed wrapper with a diff; seven listed wrappers exist. Added single-bit and sparse-input checks.
