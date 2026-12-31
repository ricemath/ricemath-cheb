# Assistant catalogue

`functions.json` lists each plain public Python function, in name order. The package copy is
`python/pyrmathcheb/assistant.json`. Precision and uncertainty forms belong to their base entry.
The four fast transforms have their own entries because they have different work arguments.
`questions.tsv` tests the same weighted word search as the supplied MCP search definition.

Units use the names from README.md: `X` is the unit of the interval coordinate, `Y` is the
unit of the curve, and `H` is the matrix unit. `Y_a` and `Y_b` are the units of two curves.
`W` is the unit of a weight supplied to a weighted approximation. `1` means a pure number.
`scratch` marks storage with no user quantity. `mixed` marks a list or record with separate
units stated in its meaning. No physical unit is assumed.

Inputs include mutable output and scratch lists because they are Python call arguments.
The output meanings state which lists hold results. Examples store those lists as named fields.
A non-None return is stored as `return` beside the lists. Scratch contents are not results.
For roots and adaptive construction, only the returned count of leading entries is valid.
For minimax, `args` follows the Python API: interval, coefficient list and work list.
The weighted form adds its weight callable before the interval. The returned record has
`levelled_error`, `max_error`, `iterations` and `status`. The first two fields have the
error unit. The other fields are pure numbers.

A JSON callback `{"polynomial": [a0, a1, ...]}` means a0 + a1*t + ... in ascending powers.
It is a finite data description, not Python source text. The checker does not evaluate text.
The examples use simple polynomials. They are documentation examples, not oracle fixtures.

The facts come from README.md, docs/pages/functions.md, docs/python.md, spec/ and the
function register in docs/bibliography/. Spreadsheet names come from docs/excel-xll.md. `definition` and `derivation` have the meanings
of the register's `definition` and `derived` kinds. Other source values name a work key.
`minimax` and `minimax_weighted` name their register entries because those entries record a citation gap. A work key
reports provenance; it does not claim that a source was read or that its gap was closed.
No README notice sentence applies to these entries.

To regenerate results and copy the catalogue, build the C library, then run:

```sh
PYTHONPATH=python python3 tools/check_assistant.py pyrmathcheb --write
PYTHONPATH=python python3 tools/check_assistant.py pyrmathcheb --self-test
PYTHONPATH=python python3 tools/check_assistant.py pyrmathcheb
```

Review every result after `--write`. The checker includes output lists so an incorrect
in-place result cannot pass merely because the function returns None. It deep-copies
arguments before each call. Repeated checks leave the example arguments unchanged.
The package test opens the catalogue with `importlib.resources.files("pyrmathcheb")`.
The gate runs that test against both the source package and the installed wheel.
