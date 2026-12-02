package cheb

import (
	"errors"
	"fmt"
	"math"
	"os"
	"path/filepath"
	"reflect"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-cheb-rust/go/internal/fixture"
)

func TestVersionAndModule(t *testing.T) {
	data, err := os.ReadFile("../Cargo.toml")
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(string(data), `version = "`+Version+`"`) {
		t.Fatal("version differs from Cargo.toml")
	}
	data, err = os.ReadFile("go.mod")
	if err != nil {
		t.Fatal(err)
	}
	if string(data) != "module github.com/ricemath/ricemath-cheb-rust/go\n\ngo 1.24\n" {
		t.Fatal("unexpected module declaration")
	}
	if _, err = os.Stat("go.sum"); !errors.Is(err, os.ErrNotExist) {
		t.Fatal("go.sum must not exist", err)
	}
}

func checkError[E error](t *testing.T, value E, sentinel error, text string) {
	t.Helper()
	wrapped := fmt.Errorf("wrapped: %w", value)
	if value.Error() != text {
		t.Fatalf("got %q, want %q", value.Error(), text)
	}
	for _, target := range []error{ErrInvalidInput, ErrTooLarge, ErrLengthMismatch, ErrSliceTooShort, ErrEmptySlice, ErrNoConvergence} {
		if errors.Is(wrapped, target) != (target == sentinel) {
			t.Fatalf("wrong sentinel match: %v", target)
		}
	}
	var found E
	if !errors.As(wrapped, &found) || !reflect.DeepEqual(found, value) {
		t.Fatal("errors.As lost type or fields")
	}
	if errors.Is(wrapped, errors.New(text)) {
		t.Fatal("unrelated error matches")
	}
}

func TestErrors(t *testing.T) {
	checkError(t, &InvalidInputError{Name: "x", Reason: "must be finite"}, ErrInvalidInput, "invalid input x: must be finite")
	checkError(t, &TooLargeError{Name: "n", Value: 9, Max: 8}, ErrTooLarge, "n = 9 is above the limit 8")
	checkError(t, &LengthMismatchError{Name: "out", Expected: 4, Found: 3}, ErrLengthMismatch, "slice out has length 3, it must have length 4")
	checkError(t, &SliceTooShortError{Name: "work", Needed: 4, Found: 3}, ErrSliceTooShort, "slice work has length 3, it must have length 4 or more")
	checkError(t, &EmptySliceError{Name: "out"}, ErrEmptySlice, "slice out is empty")
	checkError(t, &NoConvergenceError{Reason: "iteration limit"}, ErrNoConvergence, "no convergence: iteration limit")
}

func TestFixtureTables(t *testing.T) {
	cases := []struct {
		name, header string
		rows, rows32 int
	}{
		{"adaptive", "function\ta\tb\ttol\tcap\tn_final\tl_lo\tl_hi\tts\tfts\tbound\terror", 22, 19},
		{"algebra", "op\tset\ta\tb\tout_len\to\tunit\tk", 28, 28},
		{"calculus", "op\tset\ta\tb\tcoeffs\to\tunit\tk", 108, 108},
		{"coeffs", "function\ta\tb\tkind\tn\tvalues\tcoeffs\tvscale\tcsum\tdscale\tk_vc\tk_cv\tk_f", 64, 64},
		{"eigen", "matrix\tn\th\tre\tim\tunits\tk", 18, 18},
		{"eval", "set\ta\tb\tt\tcoeffs\to\to_dec\tcsum\tdterm\tk", 728, 728},
		{"interp", "kind\tfunction\tn\tx\tvalues\to\to_dec\tlam\tk", 200, 200},
		{"points", "kind\tn\tj\tx\tw\tk", 13004, 13004},
		{"roots", "set\ta\tb\tcoeffs\tdeg\tcount\troots\tunits\tk\terror", 15, 15},
	}
	for _, tc := range cases {
		for _, suffix := range []string{"", "_f32"} {
			t.Run(tc.name+suffix, func(t *testing.T) {
				table, err := fixture.Read("../tests/fixtures/" + tc.name + suffix + ".tsv")
				if err != nil {
					t.Fatal(err)
				}
				want := tc.rows
				if suffix != "" {
					want = tc.rows32
				}
				if len(table.Rows) != want || strings.Join(table.Columns, "\t") != tc.header {
					t.Fatal("wrong rows or header")
				}
				for i, col := range table.Columns {
					if table.Col(col) != i {
						t.Fatal("wrong column index")
					}
				}
				if table.Col("absent") != -1 {
					t.Fatal("missing column found")
				}
			})
		}
	}
}

func TestFixtureReaderEdges(t *testing.T) {
	path := filepath.Join(t.TempDir(), "table.tsv")
	for _, data := range []string{"a\tb\n1\n", "a\tb\n1\t2\t3\n", "# only a comment\n", ""} {
		if err := os.WriteFile(path, []byte(data), 0o600); err != nil {
			t.Fatal(err)
		}
		if _, err := fixture.Read(path); err == nil {
			t.Fatalf("accepted malformed table %q", data)
		}
	}
	if err := os.WriteFile(path, []byte("# comment\r\na\tb\r\n# another\r\n1\t2"), 0o600); err != nil {
		t.Fatal(err)
	}
	table, err := fixture.Read(path)
	if err != nil || table.Col("b") != 1 || len(table.Rows) != 1 {
		t.Fatal("comments, CRLF or final line", err)
	}
	if _, err := fixture.Read(path + "missing"); err == nil {
		t.Fatal("missing file accepted")
	}
}

func TestFixtureNumbers(t *testing.T) {
	for _, field := range []string{"-", "nan", "inf", "-inf", "1.25", "bad"} {
		value, ok, err := fixture.Float(field)
		switch field {
		case "-":
			if ok || err != nil {
				t.Fatal("missing value")
			}
		case "nan":
			if !ok || err != nil || !math.IsNaN(value) {
				t.Fatal("NaN")
			}
		case "inf", "-inf":
			sign := 1
			if field == "-inf" {
				sign = -1
			}
			if !ok || err != nil || !math.IsInf(value, sign) {
				t.Fatal("infinity")
			}
		case "1.25":
			if !ok || err != nil || value != 1.25 {
				t.Fatal("finite value")
			}
		case "bad":
			if err == nil {
				t.Fatal("bad number accepted")
			}
		}
	}
	values, err := fixture.Floats("1.25;-2", ";")
	if err != nil || !reflect.DeepEqual(values, []float64{1.25, -2}) {
		t.Fatal("list", err)
	}
	values, err = fixture.Floats("-", ",")
	if err != nil || len(values) != 0 {
		t.Fatal("missing list")
	}
	for _, field := range []string{"1,bad", "1,-", ""} {
		if _, err := fixture.Floats(field, ","); err == nil {
			t.Fatal("bad list accepted")
		}
	}
}
