//go:build cgo

package chebcgo

import (
	"errors"
	"fmt"
	"math"
	"os"
	"reflect"
	"strings"
	"sync"
	"testing"

	cheb "github.com/ricemath/ricemath-cheb-rust/go"
	"github.com/ricemath/ricemath-cheb-rust/go/internal/fixture"
)

func number(s string) float64 {
	v, ok, err := fixture.Float(s)
	if err != nil || !ok {
		panic(s)
	}
	return v
}

func list[T cheb.Float](s string) []T {
	v, err := fixture.Floats(s, ",")
	if err != nil {
		panic(err)
	}
	out := make([]T, len(v))
	for i := range v {
		out[i] = T(v[i])
	}
	return out
}

func table(t testing.TB, name string, single bool) *fixture.Table {
	t.Helper()
	if single {
		name += "_f32"
	}
	v, err := fixture.Read("../../tests/fixtures/" + name + ".tsv")
	if err != nil {
		t.Fatal(err)
	}
	return v
}

// Given concurrent valid and invalid calls, each call must keep its own result and detail.
func TestConcurrentCalls(t *testing.T) {
	var wg sync.WaitGroup
	for i := range 8 {
		wg.Add(1)
		go func() {
			defer wg.Done()
			for range 20 {
				v, e := EvalSeries([]float64{float64(i), 1}, 0.5)
				if e != nil || v != float64(i)+0.5 {
					t.Errorf("%g %v", v, e)
				}
				_, e = EvalSeries([]float64{1}, math.NaN())
				var invalid *cheb.InvalidInputError
				if !errors.As(e, &invalid) || invalid.Name != "x" {
					t.Errorf("%v", e)
				}
			}
		}()
	}
	wg.Wait()
}

type replayCase[T cheb.Float] struct {
	args   []any
	output []T
	scalar bool
}

func (c replayCase[T]) invoke(f any) ([]float64, error) {
	args := make([]reflect.Value, len(c.args))
	for i, a := range c.args {
		args[i] = reflect.ValueOf(a)
	}
	r := reflect.ValueOf(f).Call(args)
	if !r[len(r)-1].IsNil() {
		err, ok := r[len(r)-1].Interface().(error)
		if !ok {
			panic("last result must be an error")
		}
		return nil, err
	}
	out := c.output
	if c.scalar {
		return []float64{r[0].Float()}, nil
	}
	if len(r) == 2 {
		out = out[:int(r[0].Int())]
	}
	values := make([]float64, len(out))
	for i, v := range out {
		values[i] = float64(v)
	}
	return values, nil
}

func epsilon[T cheb.Float]() float64 {
	if T(1)+T(0x1p-24) == T(1) {
		return 0x1p-23
	}
	return 0x1p-52
}

func smokeCase[T cheb.Float](op int) replayCase[T] {
	iv := cheb.IntervalUnit[T]()
	c := []T{2, 1}
	out := make([]T, 2)
	r := replayCase[T]{output: out}
	switch op {
	case 0, 1, 8, 9:
		r.args = []any{out}
	case 2, 10, 11:
		r.args = []any{c, T(0.25)}
		r.scalar = true
	case 3:
		r.args = []any{iv, c, T(0.25)}
		r.scalar = true
	case 4, 5, 6, 7:
		r.args = []any{c, out}
	case 12:
		r.args = []any{iv, c, out}
	case 13:
		r.output = make([]T, 3)
		r.args = []any{iv, c, r.output}
	case 14:
		r.args = []any{iv, c}
		r.scalar = true
	case 15, 16:
		r.args = []any{c, []T{1, 3}, out}
	case 17:
		r.output = make([]T, 4)
		r.args = []any{[]T{2, 1, 0, 3}, 2, r.output[:2], r.output[2:]}
	case 18:
		r.args = []any{iv, []T{T(0.125), 1}, out, make([]T, 3)}
	case 19:
		r.args = []any{func(x T) T { return T(2*x) + 1 }, iv, out, make([]T, 2)}
	case 20:
		r.output = make([]T, 33)
		r.args = []any{func(x T) T { return T(2*x) + 1 }, iv, T(0.001), r.output, make([]T, 33)}
	}
	return r
}

// Given each interpolation fixture, both packages must pass its oracle bound.
func TestInterpolationAgreement(t *testing.T) {
	interpolation(t, false, BarycentricEval, BarycentricEvalFirst)
	interpolation(t, true, BarycentricEvalF32, BarycentricEvalFirstF32)
}

func interpolation[T cheb.Float](t *testing.T, single bool, second, first func([]T, T) (T, error)) {
	t.Helper()
	tab := table(t, "interp", single)
	equal := 0
	for _, row := range tab.Rows {
		f := func(n string) string { return row[tab.Col(n)] }
		a, b := second, cheb.BarycentricEval[T]
		if f("kind") == "first" {
			a, b = first, cheb.BarycentricEvalFirst[T]
		}
		values, x := list[T](f("values")), T(number(f("x")))
		v, e := a(values, x)
		w, d := b(values, x)
		sameError(t, e, d)
		if e != nil {
			t.Fatal(e)
		}
		compare(t, []float64{float64(v)}, []float64{float64(w)}, []float64{number(f("o"))}, []float64{number(f("k")) * epsilon[T]() * number(f("lam"))})
		if math.Float64bits(float64(v)) == math.Float64bits(float64(w)) {
			equal++
		}
	}
	t.Logf("f32=%v equal bits %d/%d rows", single, equal, len(tab.Rows))
}

// Given each C signature, both packages must return the same result within rounding error.
func TestSignatureAgreement(t *testing.T) {
	replayAll[float64](t, false, []any{
		ChebyshevPointsFirst, ChebyshevPointsSecond,
		EvalSeries, EvalSeriesOn,
		ValuesToCoeffs, CoeffsToValues,
		ValuesFirstToCoeffs, CoeffsToValuesFirst,
		BarycentricWeightsFirst, BarycentricWeightsSecond,
		BarycentricEval, BarycentricEvalFirst,
		Derivative, Integral,
		DefiniteIntegral, SeriesAdd,
		SeriesMultiply, HessenbergEigenvalues,
		Roots, FromFn,
		FromFnAdaptive,
	})
	replayAll[float32](t, true, []any{
		ChebyshevPointsFirstF32, ChebyshevPointsSecondF32,
		EvalSeriesF32, EvalSeriesOnF32,
		ValuesToCoeffsF32, CoeffsToValuesF32,
		ValuesFirstToCoeffsF32, CoeffsToValuesFirstF32,
		BarycentricWeightsFirstF32, BarycentricWeightsSecondF32,
		BarycentricEvalF32, BarycentricEvalFirstF32,
		DerivativeF32, IntegralF32,
		DefiniteIntegralF32, SeriesAddF32,
		SeriesMultiplyF32, HessenbergEigenvaluesF32,
		RootsF32, FromFnF32,
		FromFnAdaptiveF32,
	})
}

func replayAll[T cheb.Float](t *testing.T, single bool, cfuncs []any) {
	t.Helper()
	ops := []any{
		cheb.ChebyshevPointsFirst[T], cheb.ChebyshevPointsSecond[T], cheb.EvalSeries[T],
		cheb.EvalSeriesOn[T], cheb.ValuesToCoeffs[T], cheb.CoeffsToValues[T],
		cheb.ValuesFirstToCoeffs[T], cheb.CoeffsToValuesFirst[T], cheb.BarycentricWeightsFirst[T],
		cheb.BarycentricWeightsSecond[T], cheb.BarycentricEval[T], cheb.BarycentricEvalFirst[T],
		cheb.Derivative[T], cheb.Integral[T], cheb.DefiniteIntegral[T],
		cheb.SeriesAdd[T], cheb.SeriesMultiply[T], cheb.HessenbergEigenvalues[T],
		cheb.Roots[T], cheb.FromFn[T], cheb.FromFnAdaptive[T],
	}

	for i, op := range ops {
		t.Run(fmt.Sprintf("signature=%d/f32=%v", i, single), func(t *testing.T) {
			a, b := smokeCase[T](i), smokeCase[T](i)
			x, e := a.invoke(cfuncs[i])
			y, d := b.invoke(op)
			sameError(t, e, d)
			if e != nil {
				t.Fatal(e)
			}
			bounds := make([]float64, len(x))
			for j := range x {
				bounds[j] = 128 * epsilon[T]() * (1 + math.Abs(y[j]))
			}
			compare(t, x, y, y, bounds)
		})
	}
}

func sameError(t *testing.T, a, b error) {
	t.Helper()
	if a == nil && b == nil {
		return
	}
	if a == nil || b == nil {
		t.Fatalf("errors: %v / %v", a, b)
	}
	target := reflect.New(reflect.TypeOf(b))
	if !errors.As(a, target.Interface()) {
		t.Fatalf("error types: %T / %T", a, b)
	}
	name := reflect.ValueOf(b).Elem().FieldByName("Name")
	if name.IsValid() && reflect.ValueOf(a).Elem().FieldByName("Name").String() != name.String() {
		t.Fatalf("input name: %v / %v", a, b)
	}
}

func compare(t *testing.T, x, y, w, b []float64) {
	t.Helper()
	if len(x) != len(w) || len(y) != len(w) {
		t.Fatalf("lengths %d %d want %d", len(x), len(y), len(w))
	}
	for i, a := range x {
		if i >= len(y) || i >= len(w) {
			t.Fatal("short result")
			return
		}
		oracle := w[i]
		v := y[i]
		bound := b[0]
		if len(b) > 1 {
			bound = b[i]
		}
		if !(math.Abs(a-oracle) <= bound && math.Abs(v-oracle) <= bound && math.Abs(a-v) <= 2*bound) {
			t.Fatalf("index %d: %g / %g oracle %g bound %g", i, a, v, oracle, bound)
		}
	}
}

// Given invalid arguments, errors.As must see the pure Go error type and input name.
func TestErrorDetails(t *testing.T) {
	iv := cheb.IntervalUnit[float64]()
	cases := []struct{ got, want error }{
		{ChebyshevPointsFirst(nil), cheb.ChebyshevPointsFirst[float64](nil)},
		{ChebyshevPointsSecond(make([]float64, 4098)), cheb.ChebyshevPointsSecond(make([]float64, 4098))},
		{ValuesToCoeffs([]float64{1, 2}, make([]float64, 1)), cheb.ValuesToCoeffs([]float64{1, 2}, make([]float64, 1))},
		{FromFn(func(x float64) float64 { return x }, iv, make([]float64, 2), nil), cheb.FromFn(func(x float64) float64 { return x }, iv, make([]float64, 2), nil)},
	}
	for _, c := range cases {
		sameError(t, c.got, c.want)
		if !reflect.DeepEqual(c.got, c.want) {
			t.Errorf("detail: %v / %v", c.got, c.want)
		}
	}
	_, a := EvalSeries([]float64{1}, math.NaN())
	_, b := cheb.EvalSeries([]float64{1}, math.NaN())
	sameError(t, a, b)
	_, a = EvalSeriesOn(cheb.Interval[float64]{}, []float64{1}, 0)
	b = &cheb.InvalidInputError{Name: "b"}
	sameError(t, a, b)
	sameError(t, HessenbergEigenvalues(nil, -1, nil, nil), cheb.HessenbergEigenvalues[float64](nil, -1, nil, nil))
	_, a = FromFnAdaptive(math.Abs, iv, 0x1p-40, make([]float64, 33), make([]float64, 33))
	_, b = cheb.FromFnAdaptive(math.Abs, iv, 0x1p-40, make([]float64, 33), make([]float64, 33))
	sameError(t, a, b)
	if !errors.Is(a, cheb.ErrNoConvergence) {
		t.Fatal(a)
	}
}

// Given a callback panic, C must return before Go raises the same value again.
func TestCallbackPanicsAndNestedCalls(t *testing.T) {
	panicCallbacks(t, FromFn, FromFnAdaptive)
	panicCallbacks(t, FromFnF32, FromFnAdaptiveF32)
	c := make([]float64, 2)
	err := FromFn(func(x float64) float64 {
		v, e := EvalSeries([]float64{0, 1}, x)
		if e != nil {
			panic(e)
		}
		return v
	}, cheb.IntervalUnit[float64](), c, make([]float64, 2))
	if err != nil || c[0] != 0 || c[1] != 1 {
		t.Fatalf("nested callback: %v %v", c, err)
	}
}

func panicCallbacks[T cheb.Float](t *testing.T, fixed func(func(T) T, cheb.Interval[T], []T, []T) error, adaptive func(func(T) T, cheb.Interval[T], T, []T, []T) (int, error)) {
	t.Helper()
	token := &struct{}{}
	f := func(T) T { panic(token) }
	for _, isAdaptive := range []bool{false, true} {
		func() {
			defer func() {
				if recover() != token {
					t.Error("callback panic was lost")
				}
			}()
			if isAdaptive {
				if _, err := adaptive(f, cheb.IntervalUnit[T](), T(0.01), make([]T, 33), make([]T, 33)); err != nil {
					t.Errorf("adaptive returned before callback panic: %v", err)
				}
			} else {
				if err := fixed(f, cheb.IntervalUnit[T](), make([]T, 2), make([]T, 2)); err != nil {
					t.Errorf("fixed returned before callback panic: %v", err)
				}
			}
		}()
	}
}

func benchmark(b *testing.B, f func([]float64, []float64, []float64) error) {
	b.Helper()
	tab := table(b, "interp", false)
	v := list[float64](tab.Rows[0][tab.Col("values")])
	out := make([]float64, len(v))
	b.ResetTimer()
	for b.Loop() {
		if err := f(v, v, out); err != nil {
			b.Fatal(err)
		}
	}
}

func BenchmarkValuesToCoeffsGo(b *testing.B) {
	benchmark(b, func(a, _, out []float64) error { return cheb.ValuesToCoeffs(a, out) })
}

func BenchmarkValuesToCoeffsCgo(b *testing.B) {
	benchmark(b, func(a, _, out []float64) error { return ValuesToCoeffs(a, out) })
}
func BenchmarkSeriesAddGo(b *testing.B)  { benchmark(b, cheb.SeriesAdd[float64]) }
func BenchmarkSeriesAddCgo(b *testing.B) { benchmark(b, SeriesAdd) }

// Given the rounded fresh stream, both precisions meet O with the Rust route bounds.
func sharedFresh[T cheb.Float](t *testing.T, eval func(cheb.Interval[T], []T, T) (T, error), integral func(cheb.Interval[T], []T) (T, error), first, second func([]T) error, multiply func([]T, []T, []T) error) {
	t.Helper()
	count := 0
	kind, eps := "f64", 0x1p-52
	if T(1)+T(0x1p-24) == T(1) {
		kind, eps = "f32", 0x1p-23
	}
	for _, r := range freshRows(t, kind) {
		line := strings.Join(r, "\t")
		n, x := int(number(r[2])), T(number(r[5]))
		left, right := r[6], r[7]
		if left == "" {
			left = "-"
		}
		if right == "" {
			right = "-"
		}
		c, c2 := list[T](left), list[T](right)
		out := make([]T, n)
		var got T
		var callErr error
		points := strings.HasPrefix(r[0], "chebyshev_points")
		switch r[0] {
		case "chebyshev_points_first":
			callErr = first(out)
			got = out[int(x)]
		case "chebyshev_points_second":
			callErr = second(out)
			got = out[int(x)]
		case "series_multiply":
			callErr = multiply(c, c2, out)
			got = out[int(x)]
		case "eval_series_on", "definite_integral":
			iv, e := cheb.NewInterval(T(number(r[3])), T(number(r[4])))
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
		bound := 16 * eps * number(r[9])
		if points {
			bound = 4 * eps
		}
		if callErr != nil || !(math.Abs(float64(got)-number(r[8])) <= bound) {
			t.Fatalf("%s: %g, %v", line, got, callErr)
		}
		count++
	}
	if count != 152 {
		t.Fatalf("fresh count %d", count)
	}
}

func TestSharedFreshStream(t *testing.T) {
	sharedFresh(t, EvalSeriesOn, DefiniteIntegral, ChebyshevPointsFirst, ChebyshevPointsSecond, SeriesMultiply)
	sharedFresh(t, EvalSeriesOnF32, DefiniteIntegralF32, ChebyshevPointsFirstF32, ChebyshevPointsSecondF32, SeriesMultiplyF32)
}

func freshRows(t *testing.T, kind string) [][]string {
	t.Helper()
	data, err := os.ReadFile("../../tests/sverif/generated/fresh_points.tsv")
	if err != nil {
		t.Fatal(err)
	}
	var rows [][]string
	for _, line := range strings.Split(string(data), "\n") {
		if line == "" || strings.HasPrefix(line, "#") || strings.HasPrefix(line, "fn\t") {
			continue
		}
		r := strings.Split(line, "\t")
		if len(r) != 11 {
			t.Fatal("fresh column count")
		}
		if r[1] == kind {
			rows = append(rows, r)
		}
	}
	return rows
}
