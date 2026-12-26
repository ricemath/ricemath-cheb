# Bibliography register

Every public function shows its source and its method. A gap stays visible until it is closed.

## Files

- `works.toml`: one table for each work, `[brent1973]` (first author and year). Keys: `kind` (paper, book, standard, report, dataset, web, code), `authors`, `title`, `year`, and when they exist `container`, `volume`, `issue`, `pages`, `publisher`, `edition`, `doi`, `url`. `checked` tells where the data were checked and the date, or "no". It proves the publication data, not that the work was read.
- `functions.toml`: one table for each public function, `["name"]` or `["Type::method"]`. `["Type::*"]` covers the plain accessors of a type. Keys: `kind`; `method` = `docs/methods/<module>.md#<heading>`; `refs` = list of `{work, locator, read, via, role}`; `note`.
- `read` is `direct`, `via` (then `via` is the key of the work that was read) or `none`. `role` is formula, algorithm, constants, range or see-also.
- `kind` is published (a correlation or standard), textbook, derived (this repository derives it), definition, algorithm, constants, or same-as (a bulk, `_u`, `_into` or typed form; `of` is the plain function; no refs).
- `docs/methods/<module>.md`: a section for each function that is not same-as: what it calculates, the equation with symbols and units, the steps of the code, the valid range and errors, and the derivation or the source.
- `docs/missing-citations.txt`: `name<TAB>reason`, one line for each function that is not complete.
- `first-gaps.txt`: the gap names at the start. It only gets shorter.

## Complete

A function is complete when it is definition or derived with the definition or a full derivation in its section; or another kind with one ref that has a locator and `read` direct or via; or same-as a complete function. Fitted coefficients cannot be derived. A work that nobody read has `read: none` and `locator: "missing"`.

## Tool

`python3 -I tools/bibliography.py --write` makes `works.bib`, `docs/pages/bibliography.md`, the `# References` part of each rustdoc, the Sources line in `docs/pages/functions.md` and one README line. `--check` fails with the name and what to write. A spec citation of a publication may carry `work: <key>`; its `read` may not say more than the register. The check reads the modules named in `MODULES` of the tool.
