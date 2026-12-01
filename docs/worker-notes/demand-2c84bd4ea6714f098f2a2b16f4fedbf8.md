Read the repository rules and release CI requirements.
Add the tag and manual release workflow and platform run instructions.
Check workflow structure and run tools/gate.sh.
Keep code, fixtures, dependencies, and the existing gate unchanged.
The initial check failed because the workflow did not exist. Added both task files. The C smoke test already exists; compiler flags match the gate. The final-line check reads the output stream, not a logfile, to obey the owner rule.
Workflow YAML, job matrices, triggers, C flags, shell syntax, and documentation checks pass. The stream check also passes success and failure edge cases. The full gate is running.
