package cheb

import (
	"errors"
	"fmt"
	"math"
	"testing"

	"github.com/ricemath/ricemath-cheb-rust/go/internal/fixture"
)

// evalRow is one row of eval.tsv.
type evalRow struct {
	a, b, t, bound float64
	set            string
	coeffs         []float64
	o, k           float64
}

func evalRows[T Float](t *testing.T) []evalRow {
	t.Helper()
	table, err := fixture.Read(replayPath[T]("fixtures/eval"))
	if err != nil {
		t.Fatal(err)
	}
	rows := make([]evalRow, 0, len(table.Rows))
	for _, r := range table.Rows {
		f := func(name string) string { return r[table.Col(name)] }
		rows = append(rows, evalRow{
			a: num(f("a")), b: num(f("b")), t: num(f("t")), set: f("set"),
			coeffs: listT[float64](f("coeffs")), o: num(f("o")), k: num(f("k")),
			bound: num(f("csum")) + num(f("dterm")),
		})
	}
	return rows
}

// replayEval checks |y-o| <= k*eps*(csum+dterm); unit true replays only [-1, 1] rows through EvalSeries.
func replayEval[T Float](t *testing.T, unit bool) replayReport {
	t.Helper()
	report := replayReport{}
	eps := float64(epsilon[T]())
	for _, r := range evalRows[T](t) {
		if unit && (r.a != -1 || r.b != 1) {
			continue
		}
		report.Rows++
		c := make([]T, len(r.coeffs))
		for i, v := range r.coeffs {
			c[i] = T(v)
		}
		at := fmt.Sprintf("eval %s [%g, %g] t=%g", r.set, r.a, r.b, r.t)
		var y T
		var err error
		if unit {
			y, err = EvalSeries(c, T(r.t))
		} else {
			var iv Interval[T]
			if iv, err = NewInterval(T(r.a), T(r.b)); err == nil {
				y, err = EvalSeriesOn(iv, c, T(r.t))
			}
		}
		if err != nil {
			report.Failures = append(report.Failures, at+": "+err.Error())
			continue
		}
		report.compare(at, float64(y), r.o, r.k*eps*r.bound)
	}
	nan, one := T(math.NaN()), []T{1}
	probe := func(f func([]T, T) (T, error), x string) {
		_, err := f(nil, 0)
		report.expectError("eval", err, "coeffs")
		_, err = f([]T{1, nan}, 0)
		report.expectError("eval", err, "coeffs")
		_, err = f(one, nan)
		report.expectError("eval", err, x)
	}
	if unit {
		probe(EvalSeries[T], "x")
	} else {
		probe(func(c []T, x T) (T, error) { return EvalSeriesOn(IntervalUnit[T](), c, x) }, "t")
	}
	report.requireRows("eval")
	return report
}

func TestEvalSeriesReplays(t *testing.T) {
	for _, tc := range []struct {
		name string
		unit bool
		rows int
	}{{"eval_series_on_replays_the_fixtures", false, 728}, {"eval_series_replays_the_fixtures_on_the_unit_interval", true, 182}} {
		t.Run(tc.name, func(t *testing.T) {
			for _, r := range []replayReport{replayEval[float64](t, tc.unit), replayEval[float32](t, tc.unit)} {
				if len(r.Failures) > 0 {
					t.Errorf("%s", r.message())
				}
				t.Logf("%s: %+v", tc.name, r)
				if r.Rows != tc.rows {
					t.Errorf("want %d rows, got %d", tc.rows, r.Rows)
				}
			}
		})
	}
}

// Route P: T_n(cos s) = cos(n*acos(x)) within 4*(n+1)^2*eps.
func TestUnitSeriesIsTheCosineOfNTimesTheAngle(t *testing.T) {
	for _, n := range []int{0, 1, 2, 7, 40, 200} {
		c := make([]float64, n+1)
		c[n] = 1
		tol := 4 * float64((n+1)*(n+1)) * epsilon[float64]()
		for i := 0; i <= 100; i++ {
			x := math.Cos(float64(i) * math.Pi / 100)
			want := math.Cos(float64(n) * math.Acos(x))
			y, err := EvalSeries(c, x)
			if err != nil || math.Abs(y-want) > tol {
				t.Errorf("n = %d, x = %g: %g vs %g (%v)", n, x, y, want, err)
			}
		}
	}
}

func TestEvalSeriesValuesAndErrors(t *testing.T) {
	if y, err := EvalSeries([]float32{2.5}, 0.3); err != nil || y != 2.5 {
		t.Errorf("constant: %v %v", y, err)
	}
	if y, err := EvalSeries([]float64{0, 0, 0, 1}, -1); err != nil || y != -1 {
		t.Errorf("T3(-1): %v %v", y, err)
	}
	_, err := EvalSeries[float64](nil, 0)
	var empty *EmptySliceError
	if !errors.As(err, &empty) || errorName(err) != "coeffs" {
		t.Errorf("empty: %v", err)
	}
	_, err = EvalSeries([]float64{1, math.NaN()}, 0)
	var invalid *InvalidInputError
	if !errors.As(err, &invalid) || errorName(err) != "coeffs" {
		t.Errorf("nan coeff: %v", err)
	}
	_, err = EvalSeries([]float32{1}, float32(math.Inf(1)))
	if errorName(err) != "x" {
		t.Errorf("inf x: %v", err)
	}
	iv, err := NewInterval(-3.0, -2.5)
	if err != nil {
		t.Fatal(err)
	}
	_, err = EvalSeriesOn(iv, []float64{1}, math.NaN())
	if errorName(err) != "t" {
		t.Errorf("nan t: %v", err)
	}
}
