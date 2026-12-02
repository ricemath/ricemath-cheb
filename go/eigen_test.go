package cheb

import (
	"errors"
	"fmt"
	"math"
	"reflect"
	"testing"

	"github.com/ricemath/ricemath-cheb-rust/go/internal/fixture"
)

// Given each generated matrix, QR must return sorted eigenvalues within its bounds.
func replayEigen[T Float](t *testing.T) replayReport {
	t.Helper()
	table, err := fixture.Read(replayPath[T]("fixtures/eigen"))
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
		if err := HessenbergEigenvalues(h, n, re, im); err != nil {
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
			best, distance := -1, math.Inf(1)
			for j := range re {
				d := math.Hypot(float64(re[j])-ore[i], float64(im[j])-oim[i])
				if !used[j] && d < distance {
					best, distance = j, d
				}
			}
			if best < 0 {
				r.Failures = append(r.Failures, at+": no finite eigenvalue match")
				continue
			}
			used[best] = true
			r.compare(at, distance, 0, num(field("k"))*units[i])
		}
	}
	return r
}

func TestHessenbergEigenvaluesReplaysTheFixtures(t *testing.T) {
	logReport(t, "eigen f64", replayEigen[float64](t), 18)
	logReport(t, "eigen f32", replayEigen[float32](t), 18)
}

// Given invalid inputs, validation must preserve buffers and return the first Rust error.
func eigenInputErrors[T Float](t *testing.T) {
	t.Helper()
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
			for i := range re {
				re[i] = 7
			}
			for i := range im {
				im[i] = 9
			}
			err := HessenbergEigenvalues(h, c.n, re, im)
			target := reflect.New(reflect.TypeOf(c.want))
			if !errors.As(err, target.Interface()) || !reflect.DeepEqual(err, c.want) {
				t.Fatalf("got %v, want %v", err, c.want)
			}
			if !(h[0] == c.bad || (isNaN(h[0]) && isNaN(c.bad))) {
				t.Fatal("matrix changed")
			}
			for _, v := range re {
				if v != 7 {
					t.Fatal("re changed")
				}
			}
			for _, v := range im {
				if v != 9 {
					t.Fatal("im changed")
				}
			}
		})
	}
}

func TestHessenbergEigenvaluesInputErrors(t *testing.T) {
	t.Run("f64", eigenInputErrors[float64])
	t.Run("f32", eigenInputErrors[float32])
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
					h[i*n+j] = T(math.NaN())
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

func TestHessenbergEigenvaluesBoundaries(t *testing.T) {
	t.Run("f64", eigenBoundaries[float64])
	t.Run("f32", eigenBoundaries[float32])
}
