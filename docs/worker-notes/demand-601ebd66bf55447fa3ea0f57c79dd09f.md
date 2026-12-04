I will inspect the C ABI and the Perl distribution before I add the bindings.
I will write focused Perl tests first, then add table-driven calls and error records.
I will check missing C exports and use only the exact exceptions authorized for this row.
I will run the focused tests and the project gate, and record any blocker here.
The C header already has all 18 routines in both precisions. The local Perl library path has both dependencies. The CodeGraph index has no code symbols, so I read the named repository files directly.
