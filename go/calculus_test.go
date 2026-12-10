package cheb

import (
	"errors"
	"fmt"
	"math"
	"os"
	"strings"
	"testing"

	"ricemath.com/cheb/internal/fixture"
)

// mustValue stops a test helper when a required operation fails.
func mustValue[T any](value T, err error) T {
	if err != nil {
		panic(err)
	}
	return value
}

func mustInterval[T Float](a, b float64) Interval[T] {
	iv, err := NewInterval(T(a), T(b))
	if err != nil {
		panic(err)
	}
	return iv
}

// readRows reads a headerless data file of tab separated rows.
func readRows(t *testing.T, path string) [][]string {
	t.Helper()
	text, err := os.ReadFile(path) //nolint:gosec // Tests supply the path.
	if err != nil {
		t.Fatal(err)
	}
	var rows [][]string
	for _, line := range strings.Split(strings.TrimSpace(string(text)), "\n") {
		if !strings.HasPrefix(line, "#") {
			rows = append(rows, strings.Split(line, "\t"))
		}
	}
	return rows
}

func listOrNil[T Float](field string) []T {
	if field == "" || field == "-" {
		return nil
	}
	return listT[T](field)
}

// replayCalc replays the rows of calculus.tsv for op through f with out of length outLen(n).
func replayCalc[T Float](t *testing.T, op string, outLen func(int) int, f func(Interval[T], []T, []T) error) replayReport {
	t.Helper()
	table, err := fixture.Read(replayPath[T](t, "fixtures/calculus"))
	if err != nil {
		t.Fatal(err)
	}
	report := replayReport{}
	for _, row := range table.Rows {
		field := func(name string) string { return row[table.Col(name)] }
		if field("op") != op {
			continue
		}
		report.Rows++
		c := listT[T](field("coeffs"))
		out := make([]T, outLen(len(c)))
		at := fmt.Sprintf("calculus %s %s [%s, %s]", op, field("set"), field("a"), field("b"))
		if err := f(mustInterval[T](num(field("a")), num(field("b"))), c, out); err != nil {
			report.Failures = append(report.Failures, at+": "+err.Error())
			continue
		}
		oracle := listT[float64](field("o"))
		for i, v := range out {
			report.compare(fmt.Sprintf("%s [%d]", at, i), float64(v), oracle[i], num(field("k"))*num(field("unit")))
		}
	}
	iv, nan := IntervalUnit[T](), T(math.NaN())
	report.expectError(op, f(iv, nil, make([]T, 1)), "coeffs")
	report.expectError(op, f(iv, []T{1, nan}, make([]T, outLen(2))), "coeffs")
	report.expectError(op, f(iv, []T{1, 1, 1}, make([]T, outLen(3)+1)), "out")
	report.requireRows(op)
	return report
}

func replayDefinite[T Float](t *testing.T) replayReport {
	t.Helper()
	table, err := fixture.Read(replayPath[T](t, "fixtures/calculus"))
	if err != nil {
		t.Fatal(err)
	}
	report := replayReport{}
	for _, row := range table.Rows {
		field := func(name string) string { return row[table.Col(name)] }
		if field("op") != "definite_integral" {
			continue
		}
		report.Rows++
		at := fmt.Sprintf("calculus definite_integral %s [%s, %s]", field("set"), field("a"), field("b"))
		y, errRow := DefiniteIntegral(mustInterval[T](num(field("a")), num(field("b"))), listT[T](field("coeffs")))
		if errRow != nil {
			report.Failures = append(report.Failures, at+": "+errRow.Error())
			continue
		}
		report.compare(at, float64(y), listT[float64](field("o"))[0], num(field("k"))*num(field("unit")))
	}
	_, err = DefiniteIntegral(IntervalUnit[T](), nil)
	report.expectError("definite", err, "coeffs")
	_, err = DefiniteIntegral(IntervalUnit[T](), []T{1, T(math.NaN())})
	report.expectError("definite", err, "coeffs")
	report.requireRows("definite_integral")
	return report
}

func logReport(t *testing.T, name string, r replayReport, rows int) {
	t.Helper()
	if len(r.Failures) > 0 {
		t.Errorf("%s", r.message())
	}
	t.Logf("%s: %+v", name, r)
	if r.Rows != rows {
		t.Errorf("%s: want %d rows, got %d", name, rows, r.Rows)
	}
}

func calculusReplay[T Float](t *testing.T) {
	t.Helper()
	logReport(t, "derivative", replayCalc(t, "derivative", func(n int) int { return n }, Derivative[T]), 36)
	logReport(t, "integral", replayCalc(t, "integral", func(n int) int { return n + 1 }, Integral[T]), 36)
	logReport(t, "definite_integral", replayDefinite[T](t), 36)
}

func TestCalculusReplayF64(t *testing.T) { calculusReplay[float64](t) }
func TestCalculusReplayF32(t *testing.T) { calculusReplay[float32](t) }

func TestIntegralIdentities(t *testing.T) {
	// Given a series on [0, 4], when integrated and differentiated, then the coefficients return.
	iv := mustInterval[float64](0, 4)
	coeffs := []float64{0.5, -0.25, 0.125, 1, -0.75}
	anti, back := make([]float64, 6), make([]float64, 6)
	if err := Integral(iv, coeffs, anti); err != nil {
		t.Fatal(err)
	}
	if err := Derivative(iv, anti, back); err != nil {
		t.Fatal(err)
	}
	bound := 64 * epsilon[float64]() * 4
	for i, v := range back {
		want := 0.0
		if i < len(coeffs) {
			want = coeffs[i]
		}
		if math.Abs(v-want) > bound {
			t.Errorf("recovered[%d] = %g, want %g", i, v, want)
		}
	}
	atB := mustValue(EvalSeriesOn(iv, anti, 4))
	atA := mustValue(EvalSeriesOn(iv, anti, 0))
	definite := mustValue(DefiniteIntegral(iv, coeffs))
	if math.Abs(definite-atB) > bound || math.Abs(atA) > bound {
		t.Errorf("definite %g, F(b) %g, F(a) %g", definite, atB, atA)
	}
}

func inputBoundaries[T Float](t *testing.T) {
	t.Helper()
	iv := IntervalUnit[T]()
	routines := map[string]func([]T, []T) error{
		"derivative": func(c, out []T) error { return Derivative(iv, c, out) },
		"integral":   func(c, out []T) error { return Integral(iv, c, out) },
	}
	for name, routine := range routines {
		for _, c := range [][]T{nil, make([]T, 4098)} {
			out := []T{1, 1, 1}
			err := routine(c, out)
			var empty *EmptySliceError
			var large *TooLargeError
			if !errors.As(err, &empty) && !errors.As(err, &large) || errorName(err) != "coeffs" || out[0] != 1 {
				t.Errorf("%s len %d: %v", name, len(c), err)
			}
			if _, err := DefiniteIntegral(iv, c); errorName(err) != "coeffs" {
				t.Errorf("definite len %d: %v", len(c), err)
			}
		}
		for _, v := range []float64{math.Inf(1), math.Inf(-1), math.NaN()} {
			out := []T{1, 1, 1}
			var invalid *InvalidInputError
			if err := routine([]T{T(v)}, out); !errors.As(err, &invalid) || invalid.Name != "coeffs" || out[1] != 1 {
				t.Errorf("%s %g: %v", name, v, err)
			}
		}
		out := []T{1, 1, 1}
		var length *LengthMismatchError
		if err := routine([]T{1}, out); !errors.As(err, &length) || length.Name != "out" || length.Found != 3 || out[2] != 1 {
			t.Errorf("%s length: %v", name, err)
		}
	}
	maximumLengthBoundaries[T](t)
}

func maximumLengthBoundaries[T Float](t *testing.T) {
	t.Helper()
	iv := IntervalUnit[T]()
	// Given 4097 coefficients of a constant, when called, then the full length is accepted.
	c := make([]T, 4097)
	c[0] = 1
	d, in := make([]T, 4097), make([]T, 4098)
	if err := Derivative(iv, c, d); err != nil || d[0] != 0 || d[4096] != 0 {
		t.Errorf("derivative max: %v", err)
	}
	if err := Integral(iv, c, in); err != nil || in[0] != 1 || in[1] != 1 || in[2] != 0 || in[4097] != 0 {
		t.Errorf("integral max: %v", err)
	}
	if y, err := DefiniteIntegral(iv, c); err != nil || y != 2 {
		t.Errorf("definite max: %v %v", y, err)
	}
}

func TestInputBoundariesF64(t *testing.T) { inputBoundaries[float64](t) }
func TestInputBoundariesF32(t *testing.T) { inputBoundaries[float32](t) }

// TestDerivativeErrorTypes: errors.As gives the error type and input name of the Rust error.
func TestDerivativeErrorTypes(t *testing.T) {
	var length *LengthMismatchError
	err := Derivative(IntervalUnit[float64](), []float64{1}, make([]float64, 3))
	if !errors.As(err, &length) || length.Name != "out" || !errors.Is(err, ErrLengthMismatch) {
		t.Fatalf("got %v", err)
	}
}

func calculus2Case[T Float](r *replayReport, at string, f []string) {
	iv := mustInterval[T](num(f[1]), num(f[2]))
	c, u, v := listOrNil[T](f[3]), T(num(f[4])), T(num(f[5]))
	m := int(num(f[6]))
	out := make([]T, len(c))
	for i := range out {
		out[i] = 1
	}
	var got []T
	var err error
	switch f[0] {
	case "derivative_at":
		var y T
		y, err = DerivativeAt(iv, c, u)
		got = []T{y}
	case "derivative_n":
		err = DerivativeN(iv, c, m, out)
		got = out
	default:
		var y T
		y, err = IntegralBetween(iv, c, u, v)
		got = []T{y}
	}
	if strings.Contains(f[7], ":") {
		r.ErrorRows++
		kind, name, _ := strings.Cut(f[7], ":")
		sentinel := map[string]error{"EmptySlice": ErrEmptySlice, "InvalidInput": ErrInvalidInput}[kind]
		if err == nil || errorName(err) != name || !errors.Is(err, sentinel) {
			r.Failures = append(r.Failures, fmt.Sprintf("%s: want %s, got %v", at, f[7], err))
		}
		return
	}
	r.Rows++
	if err != nil {
		r.Failures = append(r.Failures, at+": "+err.Error())
		return
	}
	bound := num(f[9]) * num(f[10])
	oracle, coarse := listT[float64](f[7]), listT[float64](f[8])
	for i, a := range got {
		r.compare(at, float64(a), oracle[i], bound)
		r.compare(at+" numpy", float64(a), coarse[i], bound)
	}
	calculus2Identities(r, at, iv, c, f[0], m, got, u, v, bound)
}

func calculus2Identities[T Float](r *replayReport, at string, iv Interval[T], c []T, op string, m int, got []T, u, v T, bound float64) {
	d := make([]T, len(c))
	if err := Derivative(iv, c, d); err != nil {
		r.Failures = append(r.Failures, at+": "+err.Error())
		return
	}
	switch {
	case op == "derivative_at":
		y := mustValue(EvalSeriesOn(iv, d, u))
		r.compare(at+" derivative", float64(got[0]), float64(y), bound)
	case op == "derivative_n" && m == 1:
		for i, a := range got {
			r.compare(at+" derivative", float64(a), float64(d[i]), bound)
		}
	case op == "integral_between":
		back := mustValue(IntegralBetween(iv, c, v, u))
		r.compare(at+" reversed", float64(got[0]), -float64(back), bound)
		whole := mustValue(IntegralBetween(iv, c, iv.A(), iv.B()))
		definite := mustValue(DefiniteIntegral(iv, c))
		r.compare(at+" whole", float64(whole), float64(definite), bound)
	}
}

func calculus2Replay[T Float](t *testing.T) replayReport {
	t.Helper()
	report := replayReport{}
	for i, f := range readRows(t, replayPath[T](t, "data/calculus2")) {
		calculus2Case[T](&report, fmt.Sprintf("calculus2 %s row %d", f[0], i), f)
	}
	return report
}

func calculus2Boundaries[T Float](t *testing.T) {
	t.Helper()
	iv, inf := IntervalUnit[T](), T(math.Inf(1))
	out := []T{1}
	for _, n := range []int{0, 4098} {
		c := make([]T, n)
		for i := range c {
			c[i] = inf
		}
		_, err1 := DerivativeAt(iv, c, inf)
		_, err2 := IntegralBetween(iv, c, inf, inf)
		for _, err := range []error{DerivativeN(iv, c, math.MaxInt, out), err1, err2} {
			if errorName(err) != "coeffs" || (!errors.Is(err, ErrEmptySlice) && !errors.Is(err, ErrTooLarge)) {
				t.Errorf("len %d: %v", n, err)
			}
		}
	}
	if err := DerivativeN(iv, []T{1, 1}, 0, out); !errors.Is(err, ErrLengthMismatch) || out[0] != 1 {
		t.Errorf("length: %v", err)
	}
	c, d := make([]T, 4097), make([]T, 4097)
	c[0] = 1
	if err := DerivativeN(iv, c, math.MaxInt, d); err != nil || d[0] != 0 {
		t.Errorf("max order: %v", err)
	}
	if y, err := DerivativeAt(iv, c, 1); err != nil || y != 0 {
		t.Errorf("derivative at: %v %v", y, err)
	}
	if y, err := IntegralBetween(iv, c, -1, 1); err != nil || y != 2 {
		t.Errorf("integral between: %v %v", y, err)
	}
}

func TestCalculus2GeneratedAndInputBoundaries(t *testing.T) {
	for _, r := range []replayReport{calculus2Replay[float64](t), calculus2Replay[float32](t)} {
		logReport(t, "calculus2", r, 21)
		if r.ErrorRows != 6 {
			t.Errorf("calculus2: want 6 error rows, got %d", r.ErrorRows)
		}
	}
	calculus2Boundaries[float64](t)
	calculus2Boundaries[float32](t)
}

func TestDerivativeNNegativeOrder(t *testing.T) {
	err := DerivativeN(IntervalUnit[float64](), []float64{1}, -1, make([]float64, 1))
	if errorName(err) != "m" {
		t.Errorf("got %v", err)
	}
}

// quadNodes returns the second-kind (first false) or first-kind Chebyshev nodes, by their closed form.
func quadNodes[T Float](n int, first bool) []T {
	nodes := make([]T, n)
	for j := range nodes {
		switch {
		case first:
			nodes[j] = T(-math.Cos(math.Pi * float64(2*j+1) / float64(2*n)))
		case n > 1:
			nodes[j] = T(-math.Cos(math.Pi * float64(j) / float64(n-1)))
		}
	}
	return nodes
}

func quadRow[T Float](t *testing.T, r *replayReport, f []string) {
	t.Helper()
	n := int(num(f[1]))
	eps := float64(epsilon[T]())
	for kind, rule := range []func([]T) error{ClenshawCurtisWeights[T], FejerWeights[T]} {
		w := make([]T, n)
		for i := range w {
			w[i] = T(math.Inf(1))
		}
		err := rule(w)
		if n == 0 || n > 4097 {
			r.expectError(f[0], err, "out")
			continue
		}
		r.Rows++
		at := fmt.Sprintf("quad %s n=%d kind=%d", f[0], n, kind)
		if err != nil {
			r.Failures = append(r.Failures, at+": "+err.Error())
			continue
		}
		bound := num(f[6]) * num(f[7])
		for _, column := range f[2+2*kind : 4+2*kind] {
			for i, o := range listT[float64](column) {
				r.compare(at, float64(w[i]), o, bound)
			}
		}
		var mass float64
		for i, a := range w {
			mass += float64(a)
			r.compare(at+" symmetry", float64(a), float64(w[n-1-i]), 4*eps)
		}
		r.compare(at+" mass", mass, 2, 16*eps*float64(n))
		if n <= 100 {
			quadModes(r, at, w, quadNodes[T](n, kind == 1), eps)
		}
	}
}

// quadModes checks that the rule integrates T_k for every k below n.
func quadModes[T Float](r *replayReport, at string, w, nodes []T, eps float64) {
	iv := IntervalUnit[T]()
	for k := range w {
		c := make([]T, len(w))
		c[k] = 1
		var sum T
		for j, x := range nodes {
			y := mustValue(EvalSeries(c, x))
			sum += T(w[j] * y)
		}
		exact := mustValue(DefiniteIntegral(iv, c))
		r.compare(fmt.Sprintf("%s mode %d", at, k), float64(sum), float64(exact), 64*eps)
	}
}

func TestQuadratureWeightsReplay(t *testing.T) {
	// Given oracle rows, when both types run, then every value and error meets its bound.
	for _, f32 := range []bool{false, true} {
		report := replayReport{}
		path := repoPath(t, "tests/data/quad_weights.tsv")
		if f32 {
			path = repoPath(t, "tests/data/quad_weights_f32.tsv")
			for _, f := range readRows(t, path) {
				quadRow[float32](t, &report, f)
			}
		} else {
			for _, f := range readRows(t, path) {
				quadRow[float64](t, &report, f)
			}
		}
		t.Logf("float32=%t: %+v", f32, report)
		if len(report.Failures) > 0 {
			t.Errorf("%s", report.message())
		}
		if len(readRows(t, path)) != 37 {
			t.Errorf("want 37 rows")
		}
	}
}
