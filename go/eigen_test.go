package cheb

import (
	"errors"
	"fmt"
	"math"
	"reflect"
	"testing"

	"ricemath.com/cheb/internal/fixture"
)

// Given each generated matrix, QR must return sorted eigenvalues within its bounds.
func replayEigen[T Float](t *testing.T) replayReport {
	t.Helper()
	table, err := fixture.Read(replayPath[T](t, "fixtures/eigen"))
	if err != nil {
		t.Fatal(err)
	}
	r := replayReport{}
	for _, row := range table.Rows {
		field := func(name string) string { return row[table.Col(name)] }
		n := int(num(field("n")))
		h := listT[T](field("h"))
		re, im := make([]T, n), make([]T, n)
		at := fmt.Sprintf("eigen %s n=%d", field("matrix"), n)
		r.Rows++
		if err = HessenbergEigenvalues(h, n, re, im); err != nil {
			r.Failures = append(r.Failures, at+": "+err.Error())
			continue
		}
		for i := 1; i < n; i++ {
			if re[i] < re[i-1] || (re[i] == re[i-1] && im[i] < im[i-1]) {
				r.Failures = append(r.Failures, at+": output not sorted")
			}
		}
		ore, oim, units := listT[float64](field("re")), listT[float64](field("im")), listT[float64](field("units"))
		used := make([]bool, n)
		for i := range ore {
			best, distance := 0, math.Inf(1)
			for j := range re {
				d := math.Hypot(float64(re[j])-ore[i], float64(im[j])-oim[i])
				if !used[j] && d < distance {
					best, distance = j, d
				}
			}
			used[best] = true
			r.compare(at, distance, 0, num(field("k"))*units[i])
		}
	}
	return r
}

func testEigen[T Float](t *testing.T) {
	t.Helper()
	logReport(t, "eigen", replayEigen[T](t), 18)
	eigenBoundaries[T](t)
	cases := []struct {
		name         string
		n, h, re, im int
		bad          T
		want         error
	}{
		{"empty", 0, 1, 1, 1, 1, &EmptySliceError{Name: "h"}},
		{"negative", -1, 1, 1, 1, 1, &InvalidInputError{Name: "n", Reason: "must be nonnegative"}},
		{"large", 257, 1, 1, 1, 1, &TooLargeError{Name: "n", Value: 257, Max: 256}},
		{"h length", 2, 3, 1, 1, 1, &LengthMismatchError{Name: "h", Expected: 4, Found: 3}},
		{"re length", 2, 4, 1, 1, 1, &LengthMismatchError{Name: "re", Expected: 2, Found: 1}},
		{"im length", 2, 4, 2, 3, 1, &LengthMismatchError{Name: "im", Expected: 2, Found: 3}},
		{"nan", 2, 4, 2, 2, T(math.NaN()), &InvalidInputError{Name: "h", Reason: "must be finite"}},
		{"infinity", 2, 4, 2, 2, T(math.Inf(1)), &InvalidInputError{Name: "h", Reason: "must be finite"}},
		{"negative infinity", 2, 4, 2, 2, T(math.Inf(-1)), &InvalidInputError{Name: "h", Reason: "must be finite"}},
	}
	for _, c := range cases {
		t.Run(c.name, func(t *testing.T) {
			h, re, im := make([]T, c.h), make([]T, c.re), make([]T, c.im)
			h[0] = c.bad
			for _, buffer := range [][]T{re, im} {
				for i := range buffer {
					buffer[i] = 7
				}
			}
			before := fmt.Sprint(h, re, im)
			err := HessenbergEigenvalues(h, c.n, re, im)
			target := reflect.New(reflect.TypeOf(c.want))
			if !errors.As(err, target.Interface()) || fmt.Sprintf("%#v", err) != fmt.Sprintf("%#v", c.want) {
				t.Fatalf("got %v, want %v", err, c.want)
			}
			if fmt.Sprint(h, re, im) != before {
				t.Fatal("buffer changed")
			}
		})
	}
}

// Given triangular matrices, ignored entries must be cleared and the diagonal sorted.
func eigenBoundaries[T Float](t *testing.T) {
	t.Helper()
	for _, n := range []int{1, 2, 3, 256} {
		for _, scale := range []T{0, T(0x1p-120), 1, T(0x1p120)} {
			h, re, im := make([]T, n*n), make([]T, n), make([]T, n)
			for i := range n {
				h[i*n+i] = T(T(n-i)/T(n)) * scale
				for j := 0; j < i-1; j++ {
					h[i*n+j] = 37
				}
			}
			if err := HessenbergEigenvalues(h, n, re, im); err != nil {
				t.Fatal(err)
			}
			for i := range n {
				want := T(T(i+1)/T(n)) * scale
				if re[i] != want || im[i] != 0 {
					t.Fatalf("n=%d: got (%g,%g), want (%g,0)", n, re[i], im[i], want)
				}
				for j := 0; j < i-1; j++ {
					if h[i*n+j] != 0 {
						t.Fatal("lower entry not cleared")
					}
				}
			}
		}
	}
}

func TestHessenbergEigenvalues(t *testing.T) {
	t.Run("f64", testEigen[float64])
	t.Run("f32", testEigen[float32])
}

// Given any nonfinite matrix slot, validation must reject it before writes.
func allMatrixEntriesFinite[T Float](t *testing.T) {
	t.Helper()
	for index := range 16 {
		for _, bad := range []float64{math.NaN(), math.Inf(1), math.Inf(-1)} {
			h, re, im := make([]T, 16), []T{7, 7, 7, 7}, []T{7, 7, 7, 7}
			h[index] = T(bad)
			before := fmt.Sprint(h, re, im)
			err := HessenbergEigenvalues(h, 4, re, im)
			want := &InvalidInputError{Name: "h", Reason: "must be finite"}
			if !reflect.DeepEqual(err, want) || fmt.Sprint(h, re, im) != before {
				t.Fatalf("slot %d: %v; validation changed buffers", index, err)
			}
		}
	}
}

func TestAllMatrixEntriesFinite(t *testing.T) {
	allMatrixEntriesFinite[float32](t)
	allMatrixEntriesFinite[float64](t)
}
