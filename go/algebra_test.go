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
	}{
		{"add", SeriesAdd[T], 6, 5},
		{"multiply", SeriesMultiply[T], 22, 6},
		{"series_from_monomial", func(a, out, _ []T) error { return SeriesFromMonomial(a, out) }, 9, 2},
		{"series_multiply_x", func(a, out, _ []T) error { return SeriesMultiplyX(a, out) }, 9, 2},
		{"series_to_monomial", SeriesToMonomial[T], 9, 2},
	} {
		t.Run(tc.op, func(t *testing.T) {
			var r replayReport
			if strings.HasPrefix(tc.op, "series_") {
				r = replayMonomial(t, tc.op, tc.f)
			} else {
				r = replayAlgebra(t, tc.op, tc.f)
			}
			r.finish(t)
			t.Logf("float32=%t: %+v", is32[T](), r)
			if r.Rows != tc.rows || r.ErrorRows != tc.errors {
				t.Errorf("want %d numeric and %d error rows", tc.rows, tc.errors)
			}
		})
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
