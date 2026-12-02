//go:build cgo

package chebcgo

import (
	"errors"
	"math"
	"reflect"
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

// Given fixture rows, both packages must pass the oracle bound and agree within twice that bound.
func TestInterpolationAgreement(t *testing.T) {
	agreementInterp(t, false, BarycentricEval, BarycentricEvalFirst)
	agreementInterp(t, true, BarycentricEvalF32, BarycentricEvalFirstF32)
}
func agreementInterp[T cheb.Float](t *testing.T, single bool, second, first func([]T, T) (T, error)) {
	t.Helper()
	tab := table(t, "interp", single)
	equal := 0
	eps := 0x1p-52
	if single {
		eps = 0x1p-23
	}
	for _, r := range tab.Rows {
		field := func(n string) string { return r[tab.Col(n)] }
		v, x := list[T](field("values")), T(number(field("x")))
		f, g := second, cheb.BarycentricEval[T]
		if field("kind") == "first" {
			f, g = first, cheb.BarycentricEvalFirst[T]
		}
		a, e := f(v, x)
		b, d := g(v, x)
		if e != nil || d != nil {
			t.Fatalf("%v %v", e, d)
		}
		bound := number(field("k")) * eps * number(field("lam"))
		oracle := number(field("o"))
		if math.Abs(float64(a)-oracle) > bound || math.Abs(float64(b)-oracle) > bound || math.Abs(float64(a)-float64(b)) > 2*bound {
			t.Fatalf("%v: %g %g oracle %g bound %g", r[:4], a, b, oracle, bound)
		}
		if reflect.DeepEqual(a, b) {
			equal++
		}
	}
	t.Logf("interp f32=%v: equal bits %d/%d rows", single, equal, len(tab.Rows))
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
