Fix the reported Python type and refurb findings in the C number-form generator.
Keep existing generated C forms and public signatures unchanged.
Run the generator checks and focused lint and C form tests; leave the full gate to the factory.
The index is empty. Direct source review found dictionary expansion obscured subprocess.run argument types.
Replaced the options dictionary with a shared command list and used tuple iteration to address FURB109.
All 24 focused C number-form tests passed. Pyright reports zero errors; refurb reports no findings.
Ruff rejected a shared command variable with S603. Use explicit rustfmt argument lists in both calls.
