package cheb

import (
	"errors"
	"fmt"
	"math"
	"os"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-cheb-rust/go/internal/fixture"
)

func errorIs(err, sentinel error) bool { return errors.Is(err, sentinel) }

func asTooLarge(err error, target **TooLargeError) bool { return errors.As(err, target) }

func nan[T Float]() T { return T(math.NaN()) }

func inf[T Float]() T { return T(math.Inf(1)) }

// replayWeights replays the w column of points.tsv: |y-w| <= k*eps, sign (-1)^j, second-kind ends 1/2.
func replayWeights[T Float](t *testing.T, kind string, f func([]T) error) int {
	t.Helper()
	report := replayReport{}
	for _, s := range readPointSets[T](t, kind) {
		report.Rows++
		at := fmt.Sprintf("weights %s n=%d", kind, s.n)
		y := make([]T, s.n)
		if err := f(y); err != nil {
			report.Failures = append(report.Failures, at+": "+err.Error())
			continue
		}
		for j, v := range y {
			report.compare(fmt.Sprintf("%s j=%d", at, j), float64(v), s.w[j], s.k*float64(epsilon[T]()))
			if (v < 0) != (j%2 == 1) {
				report.Failures = append(report.Failures, fmt.Sprintf("%s j=%d: wrong sign", at, j))
			}
		}
		if kind == "second" && s.n > 1 && (abs(y[0]) != 0.5 || abs(y[s.n-1]) != 0.5) {
			report.Failures = append(report.Failures, at+": end weights are not 1/2")
		}
	}
	report.expectKind(kind, f(nil), ErrEmptySlice, "out")
	report.expectKind(kind, f(make([]T, 4098)), ErrTooLarge, "out")
	return finishReplay(t, "weights "+kind, report)
}

// replayInterp replays the rows of one kind of interp.tsv, and the exact value at each point.
func replayInterp[T Float](t *testing.T, kind string, f func([]T, T) (T, error), points func([]T) error) int {
	t.Helper()
	table, err := fixture.Read(replayPath[T]("fixtures/interp"))
	if err != nil {
		t.Fatal(err)
	}
	col := table.Col
	report, last := replayReport{}, ""
	for _, row := range table.Rows {
		if row[col("kind")] != kind {
			continue
		}
		report.Rows++
		values, x := listT[T](row[col("values")]), T(num(row[col("x")]))
		at := fmt.Sprintf("interp %s %s n=%d x=%g", kind, row[col("function")], len(values), x)
		bound := num(row[col("k")]) * float64(epsilon[T]()) * num(row[col("lam")])
		if y, err := f(values, x); err != nil {
			report.Failures = append(report.Failures, at+": "+err.Error())
		} else {
			report.compare(at, float64(y), num(row[col("o")]), bound)
		}
		if key := row[col("function")] + fmt.Sprint(len(values)); key != last {
			last = key
			xs := make([]T, len(values))
			if err := points(xs); err != nil {
				t.Fatal(err)
			}
			for j, xj := range xs {
				if y, err := f(values, xj); err != nil || y != values[j] {
					report.Failures = append(report.Failures, fmt.Sprintf("%s: point %d is not exact", at, j))
				}
			}
		}
	}
	report.expectKind(kind, errOnly(f([]T{}, 0)), ErrEmptySlice, "values")
	report.expectKind(kind, errOnly(f([]T{1, nan[T]()}, 0)), ErrInvalidInput, "values")
	report.expectKind(kind, errOnly(f([]T{1, 1}, nan[T]())), ErrInvalidInput, "x")
	report.expectKind(kind, errOnly(f(make([]T, 4098), 0)), ErrTooLarge, "values")
	return finishReplay(t, "interp "+kind, report)
}

func errOnly[T Float](_ T, err error) error { return err }

func replayBarycentric[T Float](t *testing.T) {
	t.Helper()
	if n := replayWeights(t, "second", BarycentricWeightsSecond[T]); n != 16 {
		t.Errorf("second weight sets: %d", n)
	}
	if n := replayWeights(t, "first", BarycentricWeightsFirst[T]); n != 16 {
		t.Errorf("first weight sets: %d", n)
	}
	if n := replayInterp(t, "second", BarycentricEval[T], ChebyshevPointsSecond[T]); n != 100 {
		t.Errorf("second interp rows: %d", n)
	}
	if n := replayInterp(t, "first", BarycentricEvalFirst[T], ChebyshevPointsFirst[T]); n != 100 {
		t.Errorf("first interp rows: %d", n)
	}
}

func TestBarycentricEvalReplayF64(t *testing.T) { replayBarycentric[float64](t) }

func TestBarycentricEvalReplayF32(t *testing.T) { replayBarycentric[float32](t) }

func checkValidation[T Float](t *testing.T, name string, eval func([]T, T) (T, error)) {
	t.Helper()
	var report replayReport
	report.expectKind(name, errOnly(eval(nil, inf[T]())), ErrEmptySlice, "values")
	report.expectKind(name, errOnly(eval(make([]T, 4098), inf[T]())), ErrTooLarge, "values")
	report.expectKind(name, errOnly(eval([]T{inf[T]()}, inf[T]())), ErrInvalidInput, "values")
	// A node match must not skip a later invalid value.
	report.expectKind(name, errOnly(eval([]T{1, 1, inf[T]()}, 0)), ErrInvalidInput, "values")
	for _, x := range []T{inf[T](), -inf[T]()} {
		report.expectKind(name, errOnly(eval([]T{1}, x)), ErrInvalidInput, "x")
	}
	finishReplay(t, name, report)
}

func TestBarycentricEvalInputChecksPrecedeEvaluation(t *testing.T) {
	checkValidation(t, "second64", BarycentricEval[float64])
	checkValidation(t, "first64", BarycentricEvalFirst[float64])
	checkValidation(t, "second32", BarycentricEval[float32])
	checkValidation(t, "first32", BarycentricEvalFirst[float32])
	checkValidation(t, "dsecond64", BarycentricDerivative[float64])
	checkValidation(t, "dfirst32", BarycentricDerivativeFirst[float32])
}

func derivEval[T Float](first bool, y []T, x T) (T, error) {
	if first {
		return BarycentricDerivativeFirst(y, x)
	}
	return BarycentricDerivative(y, x)
}

func derivPoints[T Float](first bool, n int) []T {
	p := make([]T, n)
	f := ChebyshevPointsSecond[T]
	if first {
		f = ChebyshevPointsFirst[T]
	}
	if err := f(p); err != nil {
		panic(err)
	}
	return p
}

// derivErrorCase checks the error row of bary_derivative.tsv for one case and kind.
func derivErrorCase[T Float](r *replayReport, c string, first bool) {
	y, x := []T{1}, nan[T]()
	switch c {
	case "empty":
		y = nil
	case "large":
		y = make([]T, 4098)
	case "values_nan", "order":
		y = []T{nan[T]()}
	case "values_inf":
		y = []T{inf[T]()}
	}
	if c == "x_inf" {
		x = inf[T]()
	}
	_, err := derivEval(first, y, x)
	sentinel, name := ErrInvalidInput, "values"
	switch {
	case c == "empty":
		sentinel = ErrEmptySlice
	case c == "large":
		sentinel = ErrTooLarge
	case strings.HasPrefix(c, "x_"):
		name = "x"
	}
	r.expectKind(c, err, sentinel, name)
}

func replayDerivative[T Float](t *testing.T, path string) {
	t.Helper()
	text, err := os.ReadFile(path) //nolint:gosec // The test supplies the path.
	if err != nil {
		t.Fatal(err)
	}
	report := replayReport{}
	for _, line := range strings.Split(strings.TrimSpace(string(text)), "\n") {
		fields := strings.Split(line, "\t")
		switch {
		case strings.HasPrefix(line, "#"):
		case fields[0] == "error":
			for _, c := range fields[1:] {
				derivErrorCase[T](&report, c, false)
				derivErrorCase[T](&report, c, true)
			}
		default:
			for kind := 0; 2*kind+3 < len(fields); kind++ {
				derivRow[T](&report, line, fields[1], kind == 1, fields[2+2*kind], fields[3+2*kind])
			}
		}
	}
	if report.Rows <= 150 {
		report.Failures = append(report.Failures, fmt.Sprintf("only %d queries", report.Rows))
	}
	finishReplay(t, "bary_derivative", report)
}

func derivRow[T Float](r *replayReport, line, function string, first bool, valueList, queries string) {
	y := listT[T](valueList)
	p := derivPoints[T](first, len(y))
	for _, query := range strings.Split(queries, ";") {
		q := strings.Split(query, ",")
		var x T
		if j, ok := strings.CutPrefix(q[0], "n"); ok {
			x = p[int(num(j))]
		} else {
			x = T(num(q[0]))
		}
		oracle, bound := num(q[1]), num(q[2])*num(q[3])
		at := line[:10] + ": " + query
		got, err := derivEval(first, y, x)
		if err != nil {
			r.Failures = append(r.Failures, at+": "+err.Error())
			continue
		}
		r.Rows++
		g, tt := float64(got), float64(x)
		r.compare(at, g, oracle, bound)
		if function == "poly5" && len(y) > 5 {
			r.compare(at+" poly5", g, (5*tt*tt-6)*tt*tt+0.5, bound)
		}
		if function == "runge" {
			opp := mustValue(derivEval(first, y, -x))
			r.compare(at+" symmetry", g+float64(opp), 0, 2*bound)
		}
		r.compare(at+" numpy", g, num(q[4]), bound+1e-10*(1+math.Abs(oracle)))
	}
}

func TestBarycentricDerivativeOracleAndNumpyF64(t *testing.T) {
	replayDerivative[float64](t, "../tests/data/bary_derivative.tsv")
}

func TestBarycentricDerivativeFirstOracleAndNumpyF32(t *testing.T) {
	replayDerivative[float32](t, "../tests/data/bary_derivative_f32.tsv")
}

func derivProperties[T Float](t *testing.T) {
	t.Helper()
	for _, first := range []bool{false, true} {
		for _, n := range []int{1, 2, 3, 8, 17, 33} {
			p := derivPoints[T](first, n)
			y := make([]T, n)
			for i, x := range p {
				y[i] = 1
				if n > 2 {
					y[i] = T(x * x)
				}
			}
			bound := fromUsize[T](32*n*n) * epsilon[T]()
			for _, x := range append(append([]T{}, p...), 0.234375, 1, -1) {
				got := mustValue(derivEval(first, y, x))
				want := T(0)
				if n > 2 {
					want = 2 * x
				}
				opp := mustValue(derivEval(first, y, -x))
				if abs(got-want) > bound || abs(got+opp) > 2*bound {
					t.Errorf("first=%v n=%d x=%g: %g, want %g", first, n, x, got, want)
				}
			}
			ones := make([]T, n)
			for i := range ones {
				ones[i] = 1
			}
			for _, x := range p {
				if got, err := derivEval(first, ones, x); err != nil || got != 0 {
					t.Errorf("constant: %g %v", got, err)
				}
			}
		}
	}
}

func TestBarycentricDerivativePolynomialSymmetryAndConstants(t *testing.T) {
	derivProperties[float64](t)
	derivProperties[float32](t)
}
