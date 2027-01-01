step "number forms: generated files and examples"
python3 -I tools/gen_number_forms.py --check --complete
python3 -I tools/gen_c_number_forms.py --check
python3 -I tools/gen_python_number_forms.py --check
python3 -I tools/gen_wasm_number_forms.py --check
node --test wasm/tests/number-forms.mjs

step "XLL: deferred number-form names keep plain UDF coverage"
mkdir -p target/xll
cc -std=c11 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Iexcel-xll/src excel-xll/tests/number_forms.c -o target/xll/number-forms
target/xll/number-forms
