package cheb

import (
	"errors"
	"fmt"
	"math"
	"slices"
	"strings"
	"testing"
)

func TestSeriesAddReplay(t *testing.T) {
	checkAlgebraReplay(t, "add", SeriesAdd[float64], 6)
	checkAlgebraReplay(t, "add", SeriesAdd[float32], 6)
}

func TestSeriesMultiplyReplay(t *testing.T) {
	checkAlgebraReplay(t, "multiply", SeriesMultiply[float64], 22)
	checkAlgebraReplay(t, "multiply", SeriesMultiply[float32], 22)
}

func checkAlgebraReplay[T Float](t *testing.T, op string, f func([]T, []T, []T) error, want int) {
	t.Helper()
	report := replayAlgebra[T](t, op, f)
	report.finish(t)
	t.Logf("%s: %+v", op, report)
	if report.Rows != want {
		t.Errorf("rows = %d, want %d", report.Rows, want)
	}
}

func TestReplayRejectsChangedSeriesAdd(t *testing.T) {
	report := replayAlgebra(t, "add", func(a, b, out []float64) error {
		if err := SeriesAdd(a, b, out); err != nil {
			return err
		}
		for i := range out {
			out[i] *= 1 + 1e-6
		}
		return nil
	})
	if len(report.Failures) == 0 || !strings.HasPrefix(report.message(), "failed rows") {
		t.Fatalf("replay accepted changed values: %+v", report)
	}
	t.Logf("changed SeriesAdd rejected: %d failed checks; prefix verified", len(report.Failures))
	missing := replayAlgebra(t, "missing", SeriesAdd[float64])
	if len(missing.Failures) == 0 {
		t.Fatal("replay accepted a function with no rows")
	}
}

func TestSeriesMultiplyProductMatchesValues(t *testing.T) {
	a, b := []float64{1, .5, -.25}, []float64{0, 2, 0, 1}
	product := make([]float64, 6)
	if err := SeriesMultiply(a, b, product); err != nil {
		t.Fatal(err)
	}
	// Direct Chebyshev recurrence is independent of coefficient multiplication.
	value := func(c []float64, x float64) float64 {
		previous, current, sum := 1.0, x, c[0]
		for k := 1; k < len(c); k++ {
			sum += c[k] * current
			previous, current = current, 2*x*current-previous
		}
		return sum
	}
	for k := 0; k <= 20; k++ {
		x := -1 + 2*float64(k)/20
		left, right := value(product, x), value(a, x)*value(b, x)
		if math.Abs(left-right) > 64*eps[float64]() {
			t.Errorf("x=%g: %g vs %g", x, left, right)
		}
	}
}

func TestSeriesFromMonomialReplay(t *testing.T) {
	checkMonomialReplay(t, "series_from_monomial", SeriesFromMonomial[float64], SeriesFromMonomial[float32])
}

func TestSeriesMultiplyXReplay(t *testing.T) {
	checkMonomialReplay(t, "series_multiply_x", SeriesMultiplyX[float64], SeriesMultiplyX[float32])
}

func TestSeriesToMonomialReplay(t *testing.T) {
	report64 := replayMonomial(t, "series_to_monomial", SeriesToMonomial[float64])
	report32 := replayMonomial(t, "series_to_monomial", SeriesToMonomial[float32])
	checkMonomialReport(t, report64)
	checkMonomialReport(t, report32)
}

func checkMonomialReplay(t *testing.T, op string, f64 func([]float64, []float64) error, f32 func([]float32, []float32) error) {
	t.Helper()
	checkMonomialReport(t, replayMonomial(t, op, func(a, out, _ []float64) error { return f64(a, out) }))
	checkMonomialReport(t, replayMonomial(t, op, func(a, out, _ []float32) error { return f32(a, out) }))
}

func checkMonomialReport(t *testing.T, report replayReport) {
	t.Helper()
	report.finish(t)
	t.Logf("monomial: %+v", report)
	if report.Rows != 9 || report.ErrorRows != 2 {
		t.Errorf("want 9 numeric and 2 error rows: %+v", report)
	}
}

func TestSeriesFromMonomialRationalProperties(t *testing.T) {
	for n := 1; n <= 21; n++ {
		for _, fill := range []float64{0, .125} {
			c := make([]float64, n)
			for i := range c {
				c[i] = fill
			}
			c[n-1] = 1
			a, back := make([]float64, n), make([]float64, n)
			if err := SeriesToMonomial(c, a, make([]float64, 2*n)); err != nil {
				t.Fatal(err)
			}
			if fill == 0 {
				for _, x := range a {
					if math.Trunc(x) != x {
						t.Errorf("n=%d: noninteger %g", n, x)
					}
				}
			}
			if err := SeriesFromMonomial(a, back); err != nil {
				t.Fatal(err)
			}
			if !slices.Equal(back, c) {
				t.Errorf("n=%d: round trip %v vs %v", n, back, c)
			}
			x, product := make([]float64, n+1), make([]float64, n+1)
			if err := SeriesMultiplyX(c, x); err != nil {
				t.Fatal(err)
			}
			if err := SeriesMultiply(c, []float64{0, 1}, product); err != nil {
				t.Fatal(err)
			}
			if !slices.Equal(x, product) {
				t.Errorf("n=%d: multiply x %v vs %v", n, x, product)
			}
		}
	}
}

func TestSeriesToMonomialErrors(t *testing.T) {
	calls := []struct {
		name string
		f    func([]float64, []float64, []float64) error
	}{
		{"multiply_x", func(a, out, _ []float64) error { return SeriesMultiplyX(a, out) }},
		{"from_monomial", func(a, out, _ []float64) error { return SeriesFromMonomial(a, out) }},
		{"to_monomial", SeriesToMonomial[float64]},
	}
	for _, call := range calls {
		t.Run(call.name, func(t *testing.T) {
			out, work := []float64{7, 7, 7}, []float64{8}
			large := make([]float64, 4098)
			for i := range large {
				large[i] = math.NaN()
			}
			if err := call.f(large, out, work); !errors.Is(err, ErrTooLarge) {
				t.Errorf("large: %v", err)
			}
			if err := call.f([]float64{1}, out, work); !errors.Is(err, ErrLengthMismatch) || errorName(err) != "out" {
				t.Errorf("length: %v", err)
			}
			if !slices.Equal(out, []float64{7, 7, 7}) || work[0] != 8 {
				t.Fatal("error changed buffers")
			}
		})
	}
	out, work := []float64{7}, []float64{8}
	if err := SeriesToMonomial([]float64{1}, out, work); !errors.Is(err, ErrSliceTooShort) || errorName(err) != "work" {
		t.Errorf("work: %v", err)
	}
	if out[0] != 7 || work[0] != 8 {
		t.Fatal("short work changed buffers")
	}
	if err := SeriesMultiplyX(make([]float64, 4097), make([]float64, 4098)); err != nil {
		t.Fatal(err)
	}
}

func TestSeriesAddValidationOrder(t *testing.T) {
	for _, f := range []func([]float64, []float64, []float64) error{SeriesAdd[float64], SeriesMultiply[float64]} {
		cases := []struct {
			a, b []float64
			want error
			name string
		}{
			{nil, nil, ErrEmptySlice, "a"},
			{[]float64{math.NaN()}, nil, ErrInvalidInput, "a"},
			{[]float64{1}, nil, ErrEmptySlice, "b"},
			{make([]float64, 4098), nil, ErrTooLarge, "a"},
			{[]float64{1}, make([]float64, 4098), ErrTooLarge, "b"},
			{[]float64{1}, []float64{math.Inf(1)}, ErrInvalidInput, "b"},
		}
		for i, c := range cases {
			t.Run(fmt.Sprint(i), func(t *testing.T) {
				out := []float64{7}
				err := f(c.a, c.b, out)
				if !errors.Is(err, c.want) || errorName(err) != c.name {
					t.Errorf("got %v, want %v naming %s", err, c.want, c.name)
				}
				if out[0] != 7 {
					t.Fatal("error changed output")
				}
			})
		}
	}
}

func TestSeriesAddLengthErrorFields(t *testing.T) {
	// A length error must retain the caller's input name and both lengths.
	for _, name := range []string{"out", "coeffs"} {
		err := checkLen(name, 2, 3)
		var mismatch *LengthMismatchError
		if !errors.As(err, &mismatch) || mismatch.Name != name || mismatch.Found != 2 || mismatch.Expected != 3 {
			t.Errorf("length error lost fields: %v", err)
		}
	}
}
