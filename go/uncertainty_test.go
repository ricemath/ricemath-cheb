package cheb

import (
	"errors"
	"math"
	"testing"
)

const uncN = 9

func uncData() (v, s []float64) {
	v, s = make([]float64, uncN), make([]float64, uncN)
	for i := range v {
		v[i] = float64((i*7+3)%11)/5 - 1
		s[i] = 0.01 * float64(i+1)
	}
	return v, s
}

// uncDirect sums the squared kernel columns found from the unit-vector responses of f.
func uncDirect(t *testing.T, f func(in, out []float64) error, s []float64) []float64 {
	t.Helper()
	v := make([]float64, uncN)
	for j := 0; j < uncN; j++ {
		e, col := make([]float64, uncN), make([]float64, uncN)
		e[j] = 1
		if err := f(e, col); err != nil {
			t.Fatal(err)
		}
		for k := range v {
			v[k] += (col[k] * s[j]) * (col[k] * s[j])
		}
	}
	return v
}

func uncClose(a, b float64) bool { return math.Abs(a-b) <= 1e-12*(1+math.Abs(b)) }

func TestUncertaintyVariancesMatchDirectSumAndValuesKeepBits(t *testing.T) {
	v, s := uncData()
	c, cs, c0 := make([]float64, uncN), make([]float64, uncN), make([]float64, uncN)
	if err := ValuesToCoeffsU(v, s, c, cs); err != nil {
		t.Fatal(err)
	}
	if err := ValuesToCoeffs(v, c0); err != nil {
		t.Fatal(err)
	}
	want := uncDirect(t, ValuesToCoeffs[float64], s)
	for k := range c {
		if math.Float64bits(c[k]) != math.Float64bits(c0[k]) || !uncClose(cs[k], math.Sqrt(want[k])) {
			t.Fatalf("values to coeffs k=%d", k)
		}
	}
	y, ys, y0 := make([]float64, uncN), make([]float64, uncN), make([]float64, uncN)
	if err := CoeffsToValuesU(v, s, y, ys); err != nil {
		t.Fatal(err)
	}
	if err := CoeffsToValues(v, y0); err != nil {
		t.Fatal(err)
	}
	want = uncDirect(t, CoeffsToValues[float64], s)
	for k := range y {
		if math.Float64bits(y[k]) != math.Float64bits(y0[k]) || !uncClose(ys[k], math.Sqrt(want[k])) {
			t.Fatalf("coeffs to values k=%d", k)
		}
	}
	for _, x := range []float64{-1, -0.3, 0, 0.77, 1} {
		val, sd, err := EvalSeriesU(v, s, x)
		ref, refErr := EvalSeries(v, x)
		if refErr != nil {
			t.Fatal(refErr)
		}
		if err != nil || math.Float64bits(val) != math.Float64bits(ref) {
			t.Fatalf("eval value x=%v", x)
		}
		var variance float64
		for k := range v {
			e := make([]float64, uncN)
			e[k] = 1
			r, err := EvalSeries(e, x)
			if err != nil {
				t.Fatal(err)
			}
			variance += (r * s[k]) * (r * s[k])
		}
		if !uncClose(sd, math.Sqrt(variance)) {
			t.Fatalf("eval std x=%v", x)
		}
	}
}

func TestUncertaintyInvalidStdDevNamesStdDev(t *testing.T) {
	v, _ := uncData()
	o, os := make([]float64, uncN), make([]float64, uncN)
	for _, b := range [][]float64{{-1}, {math.NaN()}, {math.Inf(1)}, {0.1, 0.2}} {
		errs := []error{ValuesToCoeffsU(v, b, o, os), CoeffsToValuesU(v, b, o, os)}
		_, _, e := EvalSeriesU(v, b, 0.5)
		for _, err := range append(errs, e) {
			var inv *InvalidInputError
			var lm *LengthMismatchError
			switch {
			case errors.As(err, &inv):
				if inv.Name != "std_dev" {
					t.Fatalf("name %q", inv.Name)
				}
			case errors.As(err, &lm):
				if lm.Name != "std_dev" {
					t.Fatalf("name %q", lm.Name)
				}
			default:
				t.Fatalf("std %v: error %v", b, err)
			}
		}
	}
}

func TestUncertaintyZeroStdDevGivesZero(t *testing.T) {
	v, _ := uncData()
	o, os := make([]float64, uncN), make([]float64, uncN)
	for i := range os {
		os[i] = 1
	}
	zero := make([]float64, uncN)
	if err := ValuesToCoeffsU(v, []float64{0}, o, os); err != nil {
		t.Fatal(err)
	}
	for _, x := range os {
		if x != 0 {
			t.Fatal("not zero")
		}
	}
	if err := CoeffsToValuesU(v, zero, o, os); err != nil {
		t.Fatal(err)
	}
	_, sd, err := EvalSeriesU(v, []float64{0}, 0.3)
	if err != nil {
		t.Fatal(err)
	}
	if sd != 0 {
		t.Fatal("eval not zero")
	}
}

func TestAmplitudePhaseFlagsZeroWithinUncertainty(t *testing.T) {
	a, as, p, ps, err := AmplitudePhase(0.0, 0.1, 2.0, 0.1)
	if err != nil || a != 2 || math.Abs(p-math.Pi/2) > 1e-12 || as <= 0 || ps <= 0 {
		t.Fatalf("got %v %v %v %v %v", a, as, p, ps, err)
	}
	for _, c := range [][2]float64{{0, 0}, {0.1, 0.1}, {0.5, 0}} {
		_, _, _, _, err := AmplitudePhase(c[0], 0.5, c[1], 0.5)
		var inv *InvalidInputError
		if !errors.As(err, &inv) || inv.Name != "amplitude" {
			t.Fatalf("%v: %v", c, err)
		}
	}
	if _, _, _, _, err := AmplitudePhase(1.0, -1, 1, 0); err == nil {
		t.Fatal("negative std_dev accepted")
	}
}
