I will read the verification findings and reproduce the retained package test failure.
I will fix repository artifact tests so they handle the published package layout.
I will preserve the existing criteria and run focused Rust tests and affected generator checks.
The full gate is reserved for the factory under this session's rules.
The checklist parser includes a later Markdown section in its last criteria block. Two report tests also lack the folder-absence guard used by the disposition test. I will add focused parser regression cases before the repair.
