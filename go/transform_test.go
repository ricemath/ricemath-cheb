package cheb

import (
	"errors"
	"math"
	"testing"

	"ricemath.com/cheb/internal/fixture"
)

// replayCoeffs replays the rows of one kind of coeffs.tsv. direction "vc" maps
// values to coeffs, anything else maps coeffs to values; kfn is the column of k.
func replayCoeffs[T Float](t *testing.T, kind string, toCoeffs bool, f func([]T, []T) error) int {
	t.Helper()
	table, err := fixture.Read(replayPath[T](t, "fixtures/coeffs"))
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

func TestFastDirectAgreement(t *testing.T) {
	fastAgreement[float64](t)
	fastAgreement[float32](t)
}

func fastAgreement[T Float](t *testing.T) {
	t.Helper()
	pairs := []struct {
		fast    func([]T, []T, []T) error
		direct  func([]T, []T) error
		forward bool
	}{
		{ValuesToCoeffsFast[T], ValuesToCoeffs[T], true},
		{ValuesFirstToCoeffsFast[T], ValuesFirstToCoeffs[T], true},
		{CoeffsToValuesFast[T], CoeffsToValues[T], false},
		{CoeffsToValuesFirstFast[T], CoeffsToValuesFirst[T], false},
	}
	for n := 1; n <= 201; n++ {
		size := n
		if n == 201 {
			size = 4097
		}
		input := make([]T, size)
		for j := range input {
			input[j] = T(float64(j*37%101)/101 - 0.5)
		}
		count, err := FastWorkLen[T](size)
		if err != nil {
			t.Fatal(err)
		}
		work := make([]T, count)
		a, b := make([]T, size), make([]T, size)
		for _, pair := range pairs {
			if err := pair.direct(input, a); err != nil {
				t.Fatal(err)
			}
			if err := pair.fast(input, b, work); err != nil {
				t.Fatal(err)
			}
			bound := 2e-7
			if pair.forward {
				bound = 2e-11
			}
			if is32[T]() {
				bound = 256 * float64(epsilon[T]()) * float64(size) * 0.5 * math.Sqrt(float64(size))
				if pair.forward {
					bound = 1e-4
				}
			}
			for j, x := range a {
				if math.Abs(float64(x-b[j])) > bound {
					t.Fatalf("n=%d index=%d: %g vs %g bound %g", size, j, x, b[j], bound)
				}
			}
		}
	}
}

func TestFastLargeRoundTrip(t *testing.T) {
	const n = 1 << 20
	state := uint64(17)
	c := make([]float64, n)
	for j := range c {
		state = state*6364136223846793005 + 1
		c[j] = float64(uint32(state>>32))/float64(math.MaxUint32) - 0.5
	}
	v, back := make([]float64, n), make([]float64, n)
	count, err := FastWorkLen[float64](n)
	if err != nil {
		t.Fatal(err)
	}
	work := make([]float64, count)
	for _, first := range []bool{true, false} {
		toValues, toCoeffs := CoeffsToValuesFast[float64], ValuesToCoeffsFast[float64]
		if first {
			toValues, toCoeffs = CoeffsToValuesFirstFast[float64], ValuesFirstToCoeffsFast[float64]
		}
		if err := toValues(c, v, work); err != nil {
			t.Fatal(err)
		}
		if err := toCoeffs(v, back, work); err != nil {
			t.Fatal(err)
		}
		for j, x := range c {
			if math.Abs(x-back[j]) > 2e-10 {
				t.Fatalf("index=%d error=%g", j, math.Abs(x-back[j]))
			}
		}
	}
}

func TestFastLimitsAndErrors(t *testing.T) {
	large := make([]float32, FastMaxLen+1)
	for _, f := range []func([]float32, []float32, []float32) error{ValuesToCoeffsFast[float32], ValuesFirstToCoeffsFast[float32], CoeffsToValuesFast[float32], CoeffsToValuesFirstFast[float32]} {
		out := []float32{7}
		if err := f(large, out, nil); !errors.Is(err, ErrTooLarge) {
			t.Fatal(err)
		}
		if err := f(nil, out, nil); !errors.Is(err, ErrEmptySlice) {
			t.Fatal(err)
		}
		if err := f([]float32{float32(math.NaN())}, out, nil); !errors.Is(err, ErrInvalidInput) {
			t.Fatal(err)
		}
		if err := f([]float32{1, 2}, out, nil); !errors.Is(err, ErrLengthMismatch) {
			t.Fatal(err)
		}
		if err := f([]float32{1}, out, nil); !errors.Is(err, ErrSliceTooShort) {
			t.Fatal(err)
		}
		if out[0] != 7 {
			t.Fatal("error changed output")
		}
		count, err := FastWorkLen[float32](1)
		if err != nil {
			t.Fatal(err)
		}
		work := make([]float32, count+1)
		work[count] = 9
		if err := f([]float32{-2}, out, work[:count]); err != nil {
			t.Fatal(err)
		}
		if out[0] != -2 || work[count] != 9 {
			t.Fatal("singleton or scratch tail")
		}
	}
	for _, f := range []func([]float32, []float32) error{ValuesToCoeffs[float32], ValuesFirstToCoeffs[float32], CoeffsToValues[float32], CoeffsToValuesFirst[float32]} {
		if err := f(make([]float32, 4098), nil); !errors.Is(err, ErrTooLarge) {
			t.Fatal(err)
		}
	}
	for _, n := range []int{0, FastMaxLen + 1} {
		if _, err := FastWorkLen[float32](n); err == nil {
			t.Fatal("accepted length", n)
		}
	}
	if _, err := FastWorkLen[float32](FastMaxLen); err != nil {
		t.Fatal(err)
	}
}
