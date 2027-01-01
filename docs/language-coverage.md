# Language coverage

Each language folder of this library should have the same functions as the C header. A few functions
are not in every language yet. They are in `tools/language_gaps/LANGUAGE.txt`, one file for each
language. Each list only gets shorter. A language with no gap has no file. A function that a language
cannot have gets a row in the table below, with the reason.

`tools/language_gaps/LANGUAGE.txt`: change only the file of your language, with
`python3 -I tools/check_language_functions.py --write`.
After a merge conflict in `tools/language_gaps.txt` or in this folder: take the version of the base
(when the base does not have the file, `git rm` it), then run the same command.
Never join both sides: this brings back lines of finished functions.

| language | function | reason |
| --- | --- | --- |
| ada | fast_work_len | the name is Ricemath_Cheb.Fast.Work_Length |
| excel | from_fn | It takes a callback; an Excel worksheet function cannot take one. |
| excel | from_fn_adaptive | It takes a callback; an Excel worksheet function cannot take one. |
| excel | minimax | It takes a callback; an Excel worksheet function cannot take one. |
| excel | minimax_weighted | It takes callbacks; an Excel worksheet function cannot take one. |
| excel | minimax_work_len | It sizes the work array of minimax, which an Excel worksheet function cannot call. |
| excel-xll | from_fn | A worksheet argument cannot supply the C function callback. See docs/excel-xll.md. |
| excel-xll | from_fn_adaptive | A worksheet argument cannot supply the C function callback. See docs/excel-xll.md. |
| excel-xll | minimax | A worksheet argument cannot supply the C function callback. See docs/excel-xll.md. |
| excel-xll | minimax_weighted | A worksheet argument cannot supply the C function callback. See docs/excel-xll.md. |
| wasm | *_ratio | the forms of this language come with its own task |
| wasm | *_i64 | the forms of this language come with its own task |
| go | *_ratio | the forms of this language come with its own task |
| go | *_i64 | the forms of this language come with its own task |
| ada | *_ratio | the forms of this language come with its own task |
| ada | *_i64 | the forms of this language come with its own task |
| r | *_ratio | the forms of this language come with its own task |
| r | *_i64 | the forms of this language come with its own task |
| java | *_ratio | the forms of this language come with its own task |
| java | *_i64 | the forms of this language come with its own task |
| csharp | *_ratio | the forms of this language come with its own task |
| csharp | *_i64 | the forms of this language come with its own task |
| fortran | *_ratio | the forms of this language come with its own task |
| fortran | *_i64 | the forms of this language come with its own task |
| cobol | *_ratio | the forms of this language come with its own task |
| cobol | *_i64 | the forms of this language come with its own task |
| perl | *_ratio | the forms of this language come with its own task |
| perl | *_i64 | the forms of this language come with its own task |
| matlab | *_ratio | the forms of this language come with its own task |
| matlab | *_i64 | the forms of this language come with its own task |
| excel | *_ratio | the forms of this language come with its own task |
| excel | *_i64 | the forms of this language come with its own task |
| excel-xll | *_ratio | the forms of this language come with its own task |
| excel-xll | *_i64 | the forms of this language come with its own task |
| python | barycentric_derivative_ratio | The present Python binding has no plain callable for this function. |
| python | barycentric_derivative_i64 | The present Python binding has no plain callable for this function. |
| python | barycentric_derivative_first_ratio | The present Python binding has no plain callable for this function. |
| python | barycentric_derivative_first_i64 | The present Python binding has no plain callable for this function. |
