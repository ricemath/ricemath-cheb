//go:build cgo

package chebcgo

import (
	"errors"
	"fmt"
	"math"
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

// A replay call has fresh input and output storage for each implementation.
type replayCase[T cheb.Float] struct {
	args           []any
	output         []T
	scalar         bool
	oracle, bounds []float64
}

func (c replayCase[T]) invoke(f any) ([]float64, error) {
	args := make([]reflect.Value, len(c.args))
	for i, a := range c.args {
		args[i] = reflect.ValueOf(a)
	}
	r := reflect.ValueOf(f).Call(args)
	if !r[len(r)-1].IsNil() {
		return nil, r[len(r)-1].Interface().(error)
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

func fixedCase[T cheb.Float](f func(string) string, op string) replayCase[T] {
	iv, _ := cheb.NewInterval(T(number(f("a"))), T(number(f("b"))))
	c := list[T](f("coeffs"))
	want := list[float64](f("o"))
	out := make([]T, len(want))
	r := replayCase[T]{args: []any{iv, c, out}, output: out, oracle: want, bounds: []float64{0}}
	if op == "DefiniteIntegral" {
		r.args = []any{iv, c}
		r.scalar = true
	}
	if strings.HasPrefix(op, "EvalSeries") {
		r.args = []any{iv, c, T(number(f("t")))}
		r.scalar = true
		r.bounds[0] = number(f("k")) * (number(f("csum")) + number(f("dterm"))) * epsilon[T]()
	}
	if !strings.HasPrefix(op, "EvalSeries") {
		r.bounds[0] = number(f("k")) * number(f("unit"))
	}
	return r
}

func epsilon[T cheb.Float]() float64 {
	if T(1)+T(0x1p-24) == T(1) {
		return 0x1p-23
	}
	return 0x1p-52
}

func named[T cheb.Float](name string) func(T) T {
	switch name {
	case "const3":
		return func(T) T { return 3 }
	case "line":
		return func(x T) T { return T(2*x) - 1 }
	case "poly5":
		return func(x T) T { return T(T(T(T(x*x)-2)*x)*x+0.5) * x }
	case "exp":
		return func(x T) T { return T(math.Exp(float64(x))) }
	case "runge":
		return func(x T) T { return 1 / (1 + T(25*T(x*x))) }
	case "nearpole":
		return func(x T) T { return 1 / (1.0625 - x) }
	case "abs":
		return func(x T) T { return T(math.Abs(float64(x))) }
	case "osc":
		return func(x T) T { return T(math.Sin(float64(T(6 * x)))) }
	default:
		panic(name)
	}
}

func transformCase[T cheb.Float](f func(string) string, op string) replayCase[T] {
	in, out, scale, k := "values", "coeffs", "vscale", "k_vc"
	if strings.HasPrefix(op, "Coeffs") {
		in, out, scale, k = "coeffs", "values", "csum", "k_cv"
	}
	v, want := list[T](f(in)), list[float64](f(out))
	dest := make([]T, len(want))
	args := []any{v, dest}
	bound := number(f(k)) * epsilon[T]() * number(f(scale)) * math.Sqrt(float64(len(v)))
	if op == "FromFn" {
		iv, _ := cheb.NewInterval(T(number(f("a"))), T(number(f("b"))))
		args = []any{named[T](f("function")), iv, dest, make([]T, len(dest))}
		bound = number(f("k_f")) * epsilon[T]() * (number(f("vscale")) + number(f("dscale"))) * math.Sqrt(float64(len(v)))
	}
	return replayCase[T]{args: args, output: dest, oracle: want, bounds: []float64{bound}}
}

func specialCase[T cheb.Float](f func(string) string, op string) replayCase[T] {
	if strings.HasPrefix(op, "BarycentricEval") {
		v := list[T](f("values"))
		return replayCase[T]{args: []any{v, T(number(f("x")))}, scalar: true, oracle: []float64{number(f("o"))}, bounds: []float64{number(f("k")) * epsilon[T]() * number(f("lam"))}}
	}
	if strings.HasPrefix(op, "Series") {
		a, b := list[T](f("a")), list[T](f("b"))
		out := make([]T, int(number(f("out_len"))))
		return replayCase[T]{args: []any{a, b, out}, output: out, oracle: list[float64](f("o")), bounds: []float64{number(f("k")) * number(f("unit"))}}
	}
	out := make([]T, int(number(f("n"))))
	col := "x"
	if strings.HasPrefix(op, "BarycentricWeights") {
		col = "w"
	}
	return replayCase[T]{args: []any{out}, output: out, oracle: []float64{number(f(col))}, bounds: []float64{number(f("k")) * epsilon[T]()}}
}

// Given the shared fixtures, every wrapped routine must pass the oracle checks in both packages.
func TestFixtureAgreement(t *testing.T) {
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
	ops := []struct {
		name, file, kind string
		pure             any
	}{
		{"ChebyshevPointsFirst", "points", "first", cheb.ChebyshevPointsFirst[T]},
		{"ChebyshevPointsSecond", "points", "second", cheb.ChebyshevPointsSecond[T]},
		{"EvalSeries", "eval", "", cheb.EvalSeries[T]},
		{"EvalSeriesOn", "eval", "", cheb.EvalSeriesOn[T]},
		{"ValuesToCoeffs", "coeffs", "second", cheb.ValuesToCoeffs[T]},
		{"CoeffsToValues", "coeffs", "second", cheb.CoeffsToValues[T]},
		{"ValuesFirstToCoeffs", "coeffs", "first", cheb.ValuesFirstToCoeffs[T]},
		{"CoeffsToValuesFirst", "coeffs", "first", cheb.CoeffsToValuesFirst[T]},
		{"BarycentricWeightsFirst", "points", "first", cheb.BarycentricWeightsFirst[T]},
		{"BarycentricWeightsSecond", "points", "second", cheb.BarycentricWeightsSecond[T]},
		{"BarycentricEval", "interp", "second", cheb.BarycentricEval[T]},
		{"BarycentricEvalFirst", "interp", "first", cheb.BarycentricEvalFirst[T]},
		{"Derivative", "calculus", "derivative", cheb.Derivative[T]},
		{"Integral", "calculus", "integral", cheb.Integral[T]},
		{"DefiniteIntegral", "calculus", "definite_integral", cheb.DefiniteIntegral[T]},
		{"SeriesAdd", "algebra", "add", cheb.SeriesAdd[T]},
		{"SeriesMultiply", "algebra", "multiply", cheb.SeriesMultiply[T]},
		{"HessenbergEigenvalues", "eigen", "", cheb.HessenbergEigenvalues[T]},
		{"Roots", "roots", "", cheb.Roots[T]},
		{"FromFn", "coeffs", "second", cheb.FromFn[T]},
		{"FromFnAdaptive", "adaptive", "", cheb.FromFnAdaptive[T]},
	}
	for i, op := range ops {
		t.Run(fmt.Sprintf("%s/f32=%v", op.name, single), func(t *testing.T) {
			tab := table(t, op.file, single)
			equal, rows := 0, 0
			for _, row := range tab.Rows {
				f := func(n string) string {
					col := tab.Col(n)
					if col < 0 {
						return "-"
					}
					return row[col]
				}
				if op.kind != "" && f("kind") != op.kind && f("op") != op.kind {
					continue
				}
				if op.name == "EvalSeries" && (number(f("a")) != -1 || number(f("b")) != 1) {
					continue
				}
				a := makeCase[T](f, op.name, op.file)
				b := makeCase[T](f, op.name, op.file)
				x, e := a.invoke(cfuncs[i])
				y, d := b.invoke(op.pure)
				sameError(t, e, d)
				if e != nil {
					continue
				}
				rows++
				if op.name == "FromFnAdaptive" {
					adaptiveCheck(t, f, x, y)
					continue
				}
				if op.name == "HessenbergEigenvalues" {
					eigenCheck(t, f, x, y)
					continue
				}
				if op.file == "points" {
					j := int(number(f("j")))
					x, y = x[j:j+1], y[j:j+1]
				}
				if reflect.DeepEqual(x, y) {
					equal++
				}
				compare(t, x, y, a.oracle, a.bounds)
			}
			if rows == 0 {
				t.Fatal("no successful fixture rows")
			}
			t.Logf("equal bits %d/%d rows", equal, rows)
		})
	}
}

func makeCase[T cheb.Float](f func(string) string, op, file string) replayCase[T] {
	switch file {
	case "calculus", "eval":
		r := fixedCase[T](f, op)
		if op == "EvalSeries" {
			r.args = r.args[1:]
			r.bounds[0] = number(f("k")) * number(f("csum")) * epsilon[T]()
		}
		return r
	case "coeffs":
		return transformCase[T](f, op)
	case "roots":
		c := list[T](f("coeffs"))
		degree := int(number(f("deg")))
		out := make([]T, degree)
		iv, _ := cheb.NewInterval(T(number(f("a"))), T(number(f("b"))))
		units := list[float64](f("units"))
		for i := range units {
			units[i] *= number(f("k"))
		}
		return replayCase[T]{args: []any{iv, c, out, make([]T, degree*degree+2*degree)}, output: out, oracle: list[float64](f("roots")), bounds: units}
	case "eigen":
		n := int(number(f("n")))
		out := make([]T, 2*n)
		return replayCase[T]{args: []any{list[T](f("h")), n, out[:n], out[n:]}, output: out}
	case "adaptive":
		capC, capW, _ := strings.Cut(f("cap"), "/")
		if capW == "" {
			capW = capC
		}
		out := make([]T, int(number(capC)))
		iv, _ := cheb.NewInterval(T(number(f("a"))), T(number(f("b"))))
		return replayCase[T]{args: []any{named[T](f("function")), iv, T(number(f("tol"))), out, make([]T, int(number(capW)))}, output: out}
	default:
		return specialCase[T](f, op)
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

func eigenCheck(t *testing.T, f func(string) string, x, y []float64) {
	t.Helper()
	re, im, u := list[float64](f("re")), list[float64](f("im")), list[float64](f("units"))
	n := len(re)
	for _, v := range [][]float64{x, y} {
		used := make([]bool, n)
		for i := range re {
			best, d := 0, math.Inf(1)
			for j := range n {
				delta := math.Hypot(v[j]-re[i], v[n+j]-im[i])
				if !used[j] && delta < d {
					best, d = j, delta
				}
			}
			used[best] = true
			if d > number(f("k"))*u[i] {
				t.Fatal("eigenvalue outside oracle bound")
			}
		}
	}
	for i := range n {
		if math.Hypot(x[i]-y[i], x[n+i]-y[n+i]) > 2*number(f("k"))*u[i] {
			t.Fatal("eigenvalue agreement")
		}
	}
}

func adaptiveCheck(t *testing.T, f func(string) string, x, y []float64) {
	t.Helper()
	lo, hi := int(number(f("l_lo"))), int(number(f("l_hi")))
	if len(x) < lo || len(x) > hi || len(y) < lo || len(y) > hi {
		t.Fatal("adaptive length")
	}
	iv, _ := cheb.NewInterval(number(f("a")), number(f("b")))
	ts, w := list[float64](f("ts")), list[float64](f("fts"))
	for i, tp := range ts {
		a, e := cheb.EvalSeriesOn(iv, x, tp)
		b, d := cheb.EvalSeriesOn(iv, y, tp)
		if e != nil || d != nil {
			t.Fatal(e, d)
		}
		compare(t, []float64{a}, []float64{b}, w[i:i+1], []float64{number(f("bound"))})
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
	_, b = cheb.EvalSeriesOn(cheb.Interval[float64]{}, []float64{1}, 0)
	sameError(t, a, b)
	sameError(t, HessenbergEigenvalues(nil, -1, nil, nil), cheb.HessenbergEigenvalues[float64](nil, -1, nil, nil))
}

// Given a callback panic, C must return before Go raises the same value again.
func TestCallbackPanicsAndNestedCalls(t *testing.T) {
	token := &struct{}{}
	for _, adaptive := range []bool{false, true} {
		for _, single := range []bool{false, true} {
			func() {
				defer func() {
					if recover() != token {
						t.Error("callback panic was lost")
					}
				}()
				if single {
					f := func(float32) float32 { panic(token) }
					if adaptive {
						_, _ = FromFnAdaptiveF32(f, cheb.IntervalUnit[float32](), 0.01, make([]float32, 33), make([]float32, 33))
					} else {
						_ = FromFnF32(f, cheb.IntervalUnit[float32](), make([]float32, 2), make([]float32, 2))
					}
				} else {
					f := func(float64) float64 { panic(token) }
					if adaptive {
						_, _ = FromFnAdaptive(f, cheb.IntervalUnit[float64](), 0.01, make([]float64, 33), make([]float64, 33))
					} else {
						_ = FromFn(f, cheb.IntervalUnit[float64](), make([]float64, 2), make([]float64, 2))
					}
				}
			}()
		}
	}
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
