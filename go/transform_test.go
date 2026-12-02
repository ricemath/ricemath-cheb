package cheb

import (
	"errors"
	"math"
	"testing"

	"github.com/ricemath/ricemath-cheb-rust/go/internal/fixture"
)

// replayCoeffs replays the rows of one kind of coeffs.tsv. direction "vc" maps
// values to coeffs, anything else maps coeffs to values; kfn is the column of k.
func replayCoeffs[T Float](t *testing.T, kind string, toCoeffs bool, f func([]T, []T) error) int {
	t.Helper()
	table, err := fixture.Read(replayPath[T]("fixtures/coeffs"))
	if err != nil {
		t.Fatal(err)
	}
	in, out, scale, k := "coeffs", "values", "csum", "k_cv"
	if toCoeffs {
		in, out, scale, k = "values", "coeffs", "vscale", "k_vc"
	}
	report := replayReport{}
	for _, row := range table.Rows {
		field := func(name string) string { return row[table.Col(name)] }
		if field("kind") != kind {
			continue
		}
		report.Rows++
		x, want := listT[T](field(in)), listT[float64](field(out))
		y := make([]T, len(x))
		at := kind + " " + field("function") + " n=" + field("n")
		if err := f(x, y); err != nil {
			report.Failures = append(report.Failures, at+": "+err.Error())
			continue
		}
		bound := num(field(k)) * float64(epsilon[T]()) * num(field(scale)) * math.Sqrt(float64(len(x)))
		for i, o := range want {
			report.compare(at, float64(y[i]), o, bound)
		}
	}
	probe := func(name string, err error) { report.expectError(kind, err, name) }
	one := []T{1}
	probe(in, f(nil, nil))
	probe(in, f(make([]T, 4098), make([]T, 4098)))
	probe(in, f([]T{T(math.NaN())}, one))
	probe(out, f([]T{1, 2}, one))
	report.requireRows(kind)
	t.Logf("%s rows=%d errorRows=%d worst=%g", kind, report.Rows, report.ErrorRows, report.WorstError)
	if len(report.Failures) > 0 {
		t.Error(report.message())
	}
	return report.Rows
}

func TestValuesToCoeffsReplaysTheFixtures(t *testing.T) {
	for _, kind := range []struct {
		name string
		f64  func([]float64, []float64) error
		f32  func([]float32, []float32) error
	}{{"second", ValuesToCoeffs[float64], ValuesToCoeffs[float32]}, {"first", ValuesFirstToCoeffs[float64], ValuesFirstToCoeffs[float32]}} {
		if replayCoeffs(t, kind.name, true, kind.f64) != 32 || replayCoeffs(t, kind.name, true, kind.f32) != 32 {
			t.Error("row count differs from 32")
		}
	}
}

func TestCoeffsToValuesReplaysTheFixtures(t *testing.T) {
	for _, kind := range []struct {
		name string
		f64  func([]float64, []float64) error
		f32  func([]float32, []float32) error
	}{{"second", CoeffsToValues[float64], CoeffsToValues[float32]}, {"first", CoeffsToValuesFirst[float64], CoeffsToValuesFirst[float32]}} {
		if replayCoeffs(t, kind.name, false, kind.f64) != 32 || replayCoeffs(t, kind.name, false, kind.f32) != 32 {
			t.Error("row count differs from 32")
		}
	}
}

func TestValuesToCoeffsRoundTripGivesTheValuesBack(t *testing.T) {
	pairs := []struct {
		forward, back func([]float64, []float64) error
	}{{ValuesToCoeffs[float64], CoeffsToValues[float64]}, {ValuesFirstToCoeffs[float64], CoeffsToValuesFirst[float64]}}
	for _, n := range []int{1, 2, 3, 16, 17, 100, 257} {
		v := make([]float64, n)
		vmax := math.SmallestNonzeroFloat64
		for j := range v {
			v[j] = float64(j*37%17)/16 - 0.5
			vmax = math.Max(vmax, math.Abs(v[j]))
		}
		tol := 8 * float64(n) * 0x1p-52 * vmax
		for p, pair := range pairs {
			c, w := make([]float64, n), make([]float64, n)
			if err := pair.forward(v, c); err != nil {
				t.Fatal(err)
			}
			if err := pair.back(c, w); err != nil {
				t.Fatal(err)
			}
			for j := range v {
				if math.Abs(w[j]-v[j]) > tol {
					t.Errorf("pair %d n=%d j=%d: %g vs %g", p, n, j, w[j], v[j])
				}
			}
		}
	}
}

func TestValuesToCoeffsOnePointAndErrors(t *testing.T) {
	c := make([]float32, 1)
	if err := ValuesToCoeffs([]float32{2}, c); err != nil || c[0] != 2 {
		t.Errorf("second kind: %v %v", c, err)
	}
	if err := ValuesFirstToCoeffs([]float32{-2}, c); err != nil || c[0] != -2 {
		t.Errorf("first kind: %v %v", c, err)
	}
	var length *LengthMismatchError
	err := ValuesToCoeffs([]float64{1, 2}, make([]float64, 1))
	if !errors.As(err, &length) || *length != (LengthMismatchError{Name: "coeffs", Expected: 2, Found: 1}) {
		t.Errorf("length mismatch: %v", err)
	}
	var invalid *InvalidInputError
	if err := CoeffsToValues([]float64{math.NaN()}, make([]float64, 1)); !errors.As(err, &invalid) || invalid.Name != "coeffs" {
		t.Errorf("nan: %v", err)
	}
	var empty *EmptySliceError
	if err := ValuesToCoeffs[float64](nil, nil); !errors.As(err, &empty) || empty.Name != "values" {
		t.Errorf("empty: %v", err)
	}
}
