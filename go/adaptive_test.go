package cheb

import (
	"errors"
	"fmt"
	"math"
	"strconv"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-cheb-rust/go/internal/fixture"
)

// namedFunc gives the closures of the generator (tools/oracle funcs) by name.
func namedFunc[T Float](name string) func(T) T {
	switch name {
	case "const3":
		return func(t T) T { return T(t*0) + 3 }
	case "line":
		return func(t T) T { return T(2*t) - 1 }
	case "poly5":
		return func(t T) T { return T(T(T(T(t*t)-2)*t)*t+0.5) * t }
	case "exp":
		return exp[T]
	case "runge":
		return func(t T) T { return 1 / (1 + T(25*T(t*t))) }
	case "nearpole":
		return func(t T) T { return 1 / (1.0625 - t) }
	case "abs":
		return abs[T]
	case "osc":
		return func(t T) T { return sin(T(6 * t)) }
	case "nan":
		return func(T) T { return T(math.NaN()) }
	}
	panic("unknown function " + name)
}

func adaptiveSizes(capacity int) []int {
	var out []int
	for n := 17; n <= min(capacity, 4097); n = 2*n - 1 {
		out = append(out, n)
	}
	return out
}

func adaptiveCapacity(capacity string) (coeffLen, workLen int) {
	nc, nw := 0, 0
	if c, w, ok := strings.Cut(capacity, "/"); ok {
		nc = mustValue(strconv.Atoi(c))
		nw = mustValue(strconv.Atoi(w))
	} else {
		nc = mustValue(strconv.Atoi(c))
		nw = nc
	}
	return nc, nw
}

func replayAdaptiveRow[T Float](report *replayReport, table *fixture.Table, row []string) {
	field := func(name string) string { return row[table.Col(name)] }
	iv := mustInterval[T](num(field("a")), num(field("b")))
	nc, nw := adaptiveCapacity(field("cap"))
	at := fmt.Sprintf("adaptive %s tol=%s cap=%s", field("function"), field("tol"), field("cap"))
	f, calls := namedFunc[T](field("function")), 0
	coeffs, work := make([]T, nc), make([]T, nw)
	length, err := FromFnAdaptive(func(x T) T { calls++; return f(x) }, iv, T(num(field("tol"))), coeffs, work)
	switch e := field("error"); e {
	case "NoConvergence":
		if !errors.Is(err, ErrNoConvergence) {
			report.Failures = append(report.Failures, at+": expected NoConvergence, got "+fmt.Sprint(err))
		}
		return
	case "-":
	default:
		report.expectError(at, err, e)
		return
	}
	nFinal := mustValue(strconv.Atoi(field("n_final")))
	lo := mustValue(strconv.Atoi(field("l_lo")))
	hi := mustValue(strconv.Atoi(field("l_hi")))
	if err != nil || length < lo || length > hi {
		report.Failures = append(report.Failures, fmt.Sprintf("%s: length %d (%v) not in [%d, %d]", at, length, err, lo, hi))
		return
	}
	for _, c := range coeffs[length:] {
		if c != 0 {
			report.Failures = append(report.Failures, at+": entries after the length are not 0")
			break
		}
	}
	most := 0
	for _, s := range adaptiveSizes(nc) {
		if s <= nFinal {
			most += s
		}
	}
	if calls < nFinal || calls > most {
		report.Failures = append(report.Failures, fmt.Sprintf("%s: %d calls, expected %d to %d", at, calls, nFinal, most))
	}
	fts := listT[float64](field("fts"))
	for i, tp := range listT[float64](field("ts")) {
		y, err := EvalSeriesOn(iv, coeffs[:length], T(tp))
		if err != nil {
			report.Failures = append(report.Failures, at+": "+err.Error())
			continue
		}
		report.compare(fmt.Sprintf("%s t=%g", at, tp), float64(y), fts[i], num(field("bound")))
	}
}

func replayAdaptive[T Float](t *testing.T) int {
	t.Helper()
	table, err := fixture.Read(replayPath[T]("fixtures/adaptive"))
	if err != nil {
		t.Fatal(err)
	}
	report := replayReport{}
	for _, row := range table.Rows {
		report.Rows++
		replayAdaptiveRow[T](&report, table, row)
	}
	report.requireRows("adaptive")
	t.Logf("adaptive rows=%d errorRows=%d worst=%g", report.Rows, report.ErrorRows, report.WorstError)
	if len(report.Failures) > 0 {
		t.Error(report.message())
	}
	return report.Rows
}

func TestFromFnAdaptiveReplayF64(t *testing.T) {
	if n := replayAdaptive[float64](t); n != 22 {
		t.Errorf("rows = %d, want 22", n)
	}
}

func TestFromFnAdaptiveReplayF32(t *testing.T) {
	if n := replayAdaptive[float32](t); n != 19 {
		t.Errorf("rows = %d, want 19", n)
	}
}

func filled(n int, v float64) []float64 {
	out := make([]float64, n)
	for i := range out {
		out[i] = v
	}
	return out
}

func panicFn(what string) func(float64) float64 {
	return func(float64) float64 { panic(what + " was sampled") }
}

func TestFromFnAdaptiveInputChecksPrecedeSamplingAndWrites(t *testing.T) {
	iv := IntervalUnit[float64]()
	coeffs, work := filled(32, 7), filled(64, 9)
	for _, tol := range []float64{math.NaN(), math.Inf(1), math.Inf(-1), -0.1, 0, 1} {
		_, err := FromFnAdaptive(panicFn("invalid input"), iv, tol, coeffs, work)
		if errorName(err) != "tol" || !errors.Is(err, ErrInvalidInput) {
			t.Errorf("tol %g: %v", tol, err)
		}
	}
	var short *SliceTooShortError
	_, err := FromFnAdaptive(panicFn("short coefficients"), iv, 0.001, coeffs, work)
	if !errors.As(err, &short) || *short != (SliceTooShortError{Name: "coeffs", Needed: 33, Found: 32}) {
		t.Errorf("coeffs: %v", err)
	}
	coeffs = filled(66, 7)
	_, err = FromFnAdaptive(panicFn("short work"), iv, 0.001, coeffs, work)
	if !errors.As(err, &short) || *short != (SliceTooShortError{Name: "work", Needed: 65, Found: 64}) {
		t.Errorf("work: %v", err)
	}
	for i, c := range coeffs {
		if c != 7 {
			t.Fatalf("coeffs[%d] written", i)
		}
	}
	for i, w := range work {
		if w != 9 {
			t.Fatalf("work[%d] written", i)
		}
	}
}

func TestFromFnAdaptiveZeroFunctionStopsAfterTwoSizesAndClearsWholeTail(t *testing.T) {
	coeffs, work, calls := make([]float32, 4098), make([]float32, 4097), 0
	for i := range coeffs {
		coeffs[i] = 7
	}
	length, err := FromFnAdaptive(func(float32) float32 { calls++; return 0 }, IntervalUnit[float32](), 0.001, coeffs, work)
	if err != nil || length != 1 || calls != 17+33 {
		t.Fatalf("length %d calls %d err %v", length, calls, err)
	}
	for i, c := range coeffs {
		if c != 0 {
			t.Fatalf("coeffs[%d] = %g", i, c)
		}
	}
}

func TestFromFnAdaptiveNonfiniteSamplesNameF(t *testing.T) {
	for _, bad := range []float64{math.NaN(), math.Inf(1), math.Inf(-1)} {
		calls := 0
		_, err := FromFnAdaptive(func(float64) float64 { calls++; return bad }, IntervalUnit[float64](), 0.001, make([]float64, 33), make([]float64, 33))
		if errorName(err) != "f" || !errors.Is(err, ErrInvalidInput) || calls != 1 {
			t.Errorf("%g: %v after %d calls", bad, err, calls)
		}
	}
}

func TestFromFnAdaptiveNoConvergenceKeepsLastTransformAndUnusedTail(t *testing.T) {
	coeffs, work, calls := filled(34, 7), make([]float64, 33), 0
	_, err := FromFnAdaptive(func(x float64) float64 { calls++; return math.Abs(x) }, IntervalUnit[float64](), 1e-12, coeffs, work)
	if !errors.Is(err, ErrNoConvergence) || calls != 17+33 {
		t.Fatalf("%v after %d calls", err, calls)
	}
	want := make([]float64, 33)
	if err := ValuesToCoeffs(work, want); err != nil {
		t.Fatal(err)
	}
	for i := range want {
		if coeffs[i] != want[i] {
			t.Fatalf("coeffs[%d] = %g, want %g", i, coeffs[i], want[i])
		}
	}
	if coeffs[33] != 7 {
		t.Errorf("unused tail changed: %g", coeffs[33])
	}
}
