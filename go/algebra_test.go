package cheb

import (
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

