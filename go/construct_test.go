package cheb

import (
	"errors"
	"fmt"
	"io/fs"
	"math"
	"os"
	"regexp"
	"slices"
	"strconv"
	"strings"
	"testing"

	"ricemath.com/cheb/internal/fixture"
)

func replayFromFn[T Float](t *testing.T) int {
	t.Helper()
	table, err := fixture.Read(replayPath[T](t, "fixtures/coeffs"))
	if err != nil {
		t.Fatal(err)
	}
	report := replayReport{}
	for _, row := range table.Rows {
		field := func(name string) string { return row[table.Col(name)] }
		if field("kind") != "second" {
			continue
		}
		report.Rows++
		n := mustValue(strconv.Atoi(field("n")))
		c, w := make([]T, n), make([]T, n)
		at := "from_fn " + field("function") + " n=" + field("n")
		if err := FromFn(namedFunc[T](field("function")), mustInterval[T](num(field("a")), num(field("b"))), c, w); err != nil {
			report.Failures = append(report.Failures, at+": "+err.Error())
			continue
		}
		bound := num(field("k_f")) * float64(epsilon[T]()) * (num(field("vscale")) + num(field("dscale"))) * math.Sqrt(float64(n))
		for i, o := range listT[float64](field("coeffs")) {
			report.compare(fmt.Sprintf("%s [%d]", at, i), float64(c[i]), o, bound)
		}
	}
	iv, one := IntervalUnit[T](), func(x T) T { return x }
	report.expectError("empty", FromFn(one, iv, nil, nil), "coeffs")
	report.expectError("large", FromFn(one, iv, make([]T, 4098), make([]T, 4098)), "coeffs")
	report.expectError("work", FromFn(one, iv, make([]T, 4), make([]T, 3)), "work")
	report.expectError("nan", FromFn(namedFunc[T]("nan"), iv, make([]T, 4), make([]T, 4)), "f")
	report.requireRows("from_fn")
	t.Logf("from_fn rows=%d errorRows=%d worst=%g", report.Rows, report.ErrorRows, report.WorstError)
	if len(report.Failures) > 0 {
		t.Error(report.message())
	}
	return report.Rows
}

func TestFromFnReplayF64(t *testing.T) {
	if n := replayFromFn[float64](t); n != 32 {
		t.Errorf("rows = %d, want 32", n)
	}
}

func TestFromFnReplayF32(t *testing.T) {
	if n := replayFromFn[float32](t); n != 32 {
		t.Errorf("rows = %d, want 32", n)
	}
}

func TestFromFnPolynomialTailAndCallCount(t *testing.T) {
	calls, coeffs := 0, make([]float64, 17)
	f := namedFunc[float64]("poly5")
	if err := FromFn(func(x float64) float64 { calls++; return f(x) }, IntervalUnit[float64](), coeffs, make([]float64, 17)); err != nil {
		t.Fatal(err)
	}
	if calls != 17 {
		t.Errorf("calls = %d", calls)
	}
	for k := 6; k < 17; k++ {
		if math.Abs(coeffs[k]) > 64*0x1p-52 {
			t.Errorf("k=%d: %g", k, coeffs[k])
		}
	}
}

func TestFromFnLengthChecksPrecedeSampling(t *testing.T) {
	calls, iv := 0, IntervalUnit[float64]()
	f := func(x float64) float64 { calls++; return x }
	var empty *EmptySliceError
	if err := FromFn(f, iv, nil, nil); !errors.As(err, &empty) || empty.Name != "coeffs" {
		t.Errorf("empty: %v", err)
	}
	var large *TooLargeError
	if err := FromFn(f, iv, make([]float64, 4098), nil); !errors.As(err, &large) || *large != (TooLargeError{Name: "coeffs", Value: 4098, Max: 4097}) {
		t.Errorf("large: %v", err)
	}
	var short *SliceTooShortError
	if err := FromFn(f, iv, make([]float64, 2), make([]float64, 1)); !errors.As(err, &short) || *short != (SliceTooShortError{Name: "work", Needed: 2, Found: 1}) {
		t.Errorf("short: %v", err)
	}
	if calls != 0 {
		t.Errorf("calls = %d", calls)
	}
}

func TestFromFnMappedPointsAndExtraWork(t *testing.T) {
	var points []float64
	work := filled(5, 42)
	err := FromFn(func(x float64) float64 { points = append(points, x); return x }, mustInterval[float64](0, 2), make([]float64, 3), work)
	if err != nil || !slices.Equal(points, []float64{0, 1, 2}) || !slices.Equal(work, []float64{0, 1, 2, 42, 42}) {
		t.Errorf("points %v work %v err %v", points, work, err)
	}
}

func TestFromFnNonfiniteSampleStopsBeforeTransform(t *testing.T) {
	for _, bad := range []float64{math.NaN(), math.Inf(1), math.Inf(-1)} {
		calls, coeffs := 0, filled(3, 42)
		err := FromFn(func(x float64) float64 {
			calls++
			if calls == 2 {
				return bad
			}
			return x
		}, IntervalUnit[float64](), coeffs, make([]float64, 3))
		if errorName(err) != "f" || calls != 2 || !slices.Equal(coeffs, filled(3, 42)) {
			t.Errorf("%g: %v, %d calls, coeffs %v", bad, err, calls, coeffs)
		}
	}
}

func runQuotientCompose[T Float](op string, a, b, c, w []T) error {
	if op == "series_quotient" {
		return SeriesQuotient(a, b, c, w)
	}
	return SeriesCompose(a, b, c, w)
}

func quotientComposeRow[T Float](report *replayReport, line string) {
	f := strings.Split(line, "\t")
	a, b := listT[T](f[1]), listT[T](f[2])
	n := mustValue(strconv.Atoi(f[3]))
	if f[4] == "error" {
		wn := mustValue(strconv.Atoi(f[7]))
		c := make([]T, n)
		for i := range c {
			c[i] = 1
		}
		err := runQuotientCompose(f[0], a, b, c, make([]T, wn))
		report.expectError(line, err, f[6])
		if f[5] == "InvalidInput" && !errors.Is(err, ErrInvalidInput) {
			report.Failures = append(report.Failures, line+": not an invalid input error")
		}
		for _, x := range c {
			if x != 1 {
				report.Failures = append(report.Failures, line+": coeffs written")
				break
			}
		}
		return
	}
	c, w := make([]T, n), make([]T, 2*n+1)
	for i := range c {
		c[i] = T(math.NaN())
	}
	w[2*n] = 1
	if err := runQuotientCompose(f[0], a, b, c, w); err != nil {
		report.Failures = append(report.Failures, line+": "+err.Error())
		return
	}
	if w[2*n] != 1 {
		report.Failures = append(report.Failures, line+": work beyond 2n written")
	}
	unit, k := num(f[6]), num(f[7])
	coarse := listT[float64](f[5])
	for i, o := range listT[float64](f[4]) {
		report.compare(line, float64(c[i]), o, k*unit)
		if math.Abs(o-coarse[i]) > 1e-8*(1+math.Abs(o)) {
			report.Failures = append(report.Failures, fmt.Sprintf("%s: numpy differs at %d", line, i))
		}
	}
}

func replayQuotientCompose[T Float](t *testing.T) {
	t.Helper()
	text, err := os.ReadFile(replayPath[T](t, "data/quotient_compose"))
	if err != nil {
		t.Fatal(err)
	}
	report := replayReport{}
	for _, line := range strings.Split(strings.TrimSuffix(string(text), "\n"), "\n") {
		if strings.HasPrefix(line, "#") {
			continue
		}
		report.Rows++
		quotientComposeRow[T](&report, line)
	}
	t.Logf("quotient_compose rows=%d worst=%g", report.Rows, report.WorstError)
	if report.Rows != 47 || report.ErrorRows != 7 {
		t.Errorf("rows %d, error rows %d; want 47 and 7", report.Rows, report.ErrorRows)
	}
	if len(report.Failures) > 0 {
		t.Error(report.message())
	}
}

func TestSeriesQuotientComposeRowsInBothFormats(t *testing.T) {
	replayQuotientCompose[float64](t)
	replayQuotientCompose[float32](t)
}

func chebT(m int) []float64 {
	v := make([]float64, m+1)
	v[m] = 1
	return v
}

func coefficientOrZero(coeffs []float64, i int) float64 {
	if i < len(coeffs) {
		return coeffs[i]
	}
	return 0
}

func TestSeriesQuotientComposeProperties(t *testing.T) {
	const eps = 0x1p-52
	near := func(what string, x, want, bound float64) {
		if math.Abs(x-want) > bound {
			t.Errorf("%s: %g, want %g", what, x, want)
		}
	}
	for _, mk := range [][2]int{{2, 3}, {3, 2}, {4, 4}, {1, 5}} {
		n := mk[0]*mk[1] + 4
		c := make([]float64, n)
		if err := SeriesCompose(chebT(mk[0]), chebT(mk[1]), c, make([]float64, 2*n)); err != nil {
			t.Fatal(err)
		}
		for i, x := range c {
			want := 0.0
			if i == mk[0]*mk[1] {
				want = 1
			}
			near(fmt.Sprintf("T%d o T%d c[%d]", mk[0], mk[1], i), x, want, 64*eps)
		}
	}
	a, c := []float64{0.3, -0.2, 0.5, 0.1}, make([]float64, 7)
	if err := SeriesQuotient(a, []float64{1}, c, make([]float64, 14)); err != nil {
		t.Fatal(err)
	}
	for i, x := range c {
		near("a/1", x, coefficientOrZero(a, i), 64*eps)
	}
	q, b, p := []float64{0.5, 0.25, -0.5}, []float64{2, 0.25, -0.125}, make([]float64, 5)
	if err := SeriesMultiply(q, b, p); err != nil {
		t.Fatal(err)
	}
	c, back, scale := make([]float64, 12), make([]float64, 14), 0.0
	if err := SeriesQuotient(p, b, c, make([]float64, 24)); err != nil {
		t.Fatal(err)
	}
	if err := SeriesMultiply(c, b, back); err != nil {
		t.Fatal(err)
	}
	for _, x := range p {
		scale += math.Abs(x)
	}
	for i, x := range back {
		near("(p/b)*b", x, coefficientOrZero(p, i), 64*eps*scale)
	}
	f, c := []float64{0.1, 0.2, -0.3, 0.4}, make([]float64, 6)
	if err := SeriesCompose(f, []float64{0, 1}, c, make([]float64, 12)); err != nil {
		t.Fatal(err)
	}
	for i, x := range c {
		near("f o x", x, coefficientOrZero(f, i), 64*eps)
	}
}

func rustPublicFunctions(t *testing.T) []string {
	t.Helper()
	pub := regexp.MustCompile(`(?m)^pub fn (\w+)`)
	var names []string
	for _, file := range []string{"adaptive", "algebra", "barycentric", "calculus", "clenshaw", "construct", "eigen", "points", "roots", "transform", "uncertainty"} {
		text, err := fs.ReadFile(repoDir(t, "src"), file+".rs")
		if err != nil {
			t.Fatal(err)
		}
		source, _, _ := strings.Cut(string(text), "#[cfg(test)]")
		for _, m := range pub.FindAllStringSubmatch(source, -1) {
			names = append(names, m[1])
		}
	}
	slices.Sort(names)
	return names
}

func TestEveryRustFunctionHasAGoFunction(t *testing.T) {
	ports := map[string]any{
		"values_to_coeffs_u":          ValuesToCoeffsU[float64],
		"coeffs_to_values_u":          CoeffsToValuesU[float64],
		"eval_series_u":               EvalSeriesU[float64],
		"amplitude_phase":             AmplitudePhase[float64],
		"fast_work_len":               FastWorkLen[float64],
		"values_to_coeffs_fast":       ValuesToCoeffsFast[float64],
		"values_first_to_coeffs_fast": ValuesFirstToCoeffsFast[float64],
		"coeffs_to_values_fast":       CoeffsToValuesFast[float64],
		"coeffs_to_values_first_fast": CoeffsToValuesFirstFast[float64],

		"from_fn_adaptive": FromFnAdaptive[float64], "series_add": SeriesAdd[float64],
		"series_multiply": SeriesMultiply[float64], "series_multiply_x": SeriesMultiplyX[float64],
		"series_from_monomial": SeriesFromMonomial[float64], "series_to_monomial": SeriesToMonomial[float64],
		"barycentric_weights_second": BarycentricWeightsSecond[float64], "barycentric_weights_first": BarycentricWeightsFirst[float64],
		"barycentric_eval": BarycentricEval[float64], "barycentric_eval_first": BarycentricEvalFirst[float64],
		"barycentric_derivative": BarycentricDerivative[float64], "barycentric_derivative_first": BarycentricDerivativeFirst[float64],
		"derivative": Derivative[float64], "integral": Integral[float64], "definite_integral": DefiniteIntegral[float64],
		"derivative_at": DerivativeAt[float64], "derivative_n": DerivativeN[float64], "integral_between": IntegralBetween[float64],
		"clenshaw_curtis_weights": ClenshawCurtisWeights[float64], "fejer_weights": FejerWeights[float64],
		"eval_series": EvalSeries[float64], "eval_series_on": EvalSeriesOn[float64],
		"from_fn": FromFn[float64], "series_quotient": SeriesQuotient[float64], "series_compose": SeriesCompose[float64],
		"hessenberg_eigenvalues": HessenbergEigenvalues[float64],
		"chebyshev_points_first": ChebyshevPointsFirst[float64], "chebyshev_points_second": ChebyshevPointsSecond[float64],
		"roots": Roots[float64], "series_extrema": SeriesExtrema[float64],
		"values_to_coeffs": ValuesToCoeffs[float64], "coeffs_to_values": CoeffsToValues[float64],
		"values_first_to_coeffs": ValuesFirstToCoeffs[float64], "coeffs_to_values_first": CoeffsToValuesFirst[float64],
	}
	have := make([]string, 0, len(ports))
	for name := range ports {
		have = append(have, name)
	}
	slices.Sort(have)
	want := rustPublicFunctions(t)
	if len(want) != 45 {
		t.Fatalf("want 45 Rust functions, got %d", len(want))
	}
	// The page records only uncertainty forms whose plain Go function exists.
	_, table, _ := strings.Cut(readGoDoc(t), "## Forms with uncertainty that are not in this language yet\n")
	table, _, _ = strings.Cut(table, "\n## ")
	exempt := make(map[string]bool)
	for _, line := range strings.Split(table, "\n") {
		cells := strings.Split(line, "|")
		if len(cells) != 4 {
			continue
		}
		name := strings.Trim(strings.TrimSpace(cells[1]), "`")
		if name == "Name" || strings.HasPrefix(name, "---") {
			continue
		}
		base := strings.TrimSuffix(strings.TrimSuffix(name, "_propagate"), "_u")
		if base == name || ports[base] == nil || ports[name] != nil || !slices.Contains(want, name) || strings.TrimSpace(cells[2]) == "" || exempt[name] {
			t.Fatalf("invalid uncertainty exception %q", line)
		}
		exempt[name] = true
	}
	want = slices.DeleteFunc(want, func(name string) bool { return exempt[name] })
	if !slices.Equal(have, want) {
		t.Errorf("Rust functions %v differ from Go ports %v", want, have)
	}
}
