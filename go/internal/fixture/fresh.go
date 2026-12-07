package fixture

import (
	"math"
	"strings"
	"testing"
)

// CheckFresh replays the shared rounded stream through the supplied binding calls.
// This helper is used only by tests. It imports no implementation under test.
func CheckFresh[T interface{ ~float32 | ~float64 }, I any](t *testing.T, path string, interval func(T, T) (I, error), eval func(I, []T, T) (T, error), integral func(I, []T) (T, error), first, second func([]T) error, multiply func([]T, []T, []T) error) {
	t.Helper()
	table, err := Read(path)
	if err != nil {
		t.Fatal(err)
	}

	kind, eps, count := "f64", 0x1p-52, 0
	if T(1)+T(0x1p-24) == T(1) {
		kind, eps = "f32", 0x1p-23
	}
	for _, r := range table.Rows {
		if r[1] != kind {
			continue
		}
		out := make([]T, int(freshNumber(t, r[2])))
		c, c2, x := freshList[T](t, r[6]), freshList[T](t, r[7]), T(freshNumber(t, r[5]))
		var got T
		var callErr error
		switch r[0] {
		case "chebyshev_points_first", "chebyshev_points_second", "series_multiply":
			switch r[0] {
			case "chebyshev_points_first":
				callErr = first(out)
			case "chebyshev_points_second":
				callErr = second(out)
			case "series_multiply":
				callErr = multiply(c, c2, out)
			}
			got = out[int(x)]
		case "eval_series_on", "definite_integral":
			iv, e := interval(T(freshNumber(t, r[3])), T(freshNumber(t, r[4])))
			if e != nil {
				t.Fatal(e)
			}
			if r[0] == "eval_series_on" {
				got, callErr = eval(iv, c, x)
			} else {
				got, callErr = integral(iv, c)
			}
		default:
			t.Fatalf("unknown fresh routine %s", r[0])
		}
		bound := 16 * eps * freshNumber(t, r[9])
		if strings.HasPrefix(r[0], "chebyshev_points") {
			bound = 4 * eps
		}
		if callErr != nil || !(math.Abs(float64(got)-freshNumber(t, r[8])) <= bound) {
			t.Fatalf("%v: %g, %v", r, got, callErr)
		}
		count++
	}
	if count != 143 {
		t.Fatalf("fresh count %d", count)
	}
}

// freshList converts oracle inputs to the binding precision.
func freshList[T interface{ ~float32 | ~float64 }](t *testing.T, s string) []T {
	t.Helper()
	if s == "" {
		return nil
	}
	v, e := Floats(s, ",")
	if e != nil {
		t.Fatal(e)
	}
	out := make([]T, len(v))
	for i := range v {
		out[i] = T(v[i])
	}
	return out
}

func freshNumber(t *testing.T, s string) float64 {
	t.Helper()
	v, ok, err := Float(s)
	if err != nil || !ok {
		t.Fatalf("bad number %q: %v", s, err)
	}
	return v
}
