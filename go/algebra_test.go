package cheb

import (
	"strings"
	"testing"
)

func TestSeriesAddMultiplyMonomialReplay(t *testing.T) {
	algebraReplays[float64](t)
	algebraReplays[float32](t)
}

func algebraReplays[T Float](t *testing.T) {
	t.Helper()
	for _, tc := range []struct {
		op           string
		f            func([]T, []T, []T) error
		rows, errors int
		replay       func(*testing.T, string, func([]T, []T, []T) error) replayReport
	}{
		{"add", SeriesAdd[T], 6, 5, replayAlgebra[T]},
		{"multiply", SeriesMultiply[T], 22, 6, replayAlgebra[T]},
		{"series_from_monomial", func(a, out, _ []T) error { return SeriesFromMonomial(a, out) }, 9, 2, replayMonomial[T]},
		{"series_multiply_x", func(a, out, _ []T) error { return SeriesMultiplyX(a, out) }, 9, 2, replayMonomial[T]},
		{"series_to_monomial", SeriesToMonomial[T], 9, 2, replayMonomial[T]},
	} {
		t.Run(tc.op, func(t *testing.T) {
			r := tc.replay(t, tc.op, tc.f)
			if len(r.Failures) > 0 {
				t.Errorf("%s", r.message())
			}
			t.Logf("float32=%t: %+v", is32[T](), r)
			if r.Rows != tc.rows || r.ErrorRows != tc.errors {
				t.Errorf("want %d numeric and %d error rows", tc.rows, tc.errors)
			}
		})
	}
}

func TestReplayRejectsChangedSeriesAdd(t *testing.T) {
	report := replayAlgebra(t, "add", func(a, b, out []float64) error {
		err := SeriesAdd(a, b, out)
		for i := range out {
			out[i] *= 1 + 1e-6
		}
		return err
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
