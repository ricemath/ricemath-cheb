package cheb

import (
	"errors"
	"fmt"
	"math"
	"reflect"
	"testing"

	"ricemath.com/cheb/internal/fixture"
)

func TestIntervalMapsAndChecks(t *testing.T) {
	intervalMapsAndChecks[float32](t)
	intervalMapsAndChecks[float64](t)
}

func TestIntervalNamedFloatTypes(t *testing.T) {
	type scalar32 float32
	type scalar64 float64
	intervalMapsAndChecks[scalar32](t)
	intervalMapsAndChecks[scalar64](t)
	intervalFloatHelpers[scalar32](t)
	intervalFloatHelpers[scalar64](t)
}

func intervalMapsAndChecks[T Float](t *testing.T) {
	t.Helper()
	iv, err := NewInterval(T(1000), T(1001))
	if err != nil || iv.FromUnit(-1) != 1000 || iv.FromUnit(0) != 1000.5 || iv.ToUnit(1001) != 1 || iv.HalfWidth() != 0.5 {
		t.Fatal("maps and width", err)
	}
	u := IntervalUnit[T]()
	if u.A() != -1 || u.B() != 1 || u.Mid() != 0 || iv.FromUnit(1) != iv.B() || iv.ToUnit(iv.A()) != -1 {
		t.Fatal("unit and endpoints")
	}
	if iv.FromUnit(2) != 1001.5 || iv.ToUnit(1001.5) != 2 {
		t.Fatal("extrapolation")
	}
	limit, tiny := math.MaxFloat64, math.SmallestNonzeroFloat64
	if is32[T]() {
		limit, tiny = math.MaxFloat32, math.SmallestNonzeroFloat32
	}
	big, err := NewInterval(T(-limit), T(limit))
	if err != nil || big.FromUnit(0.5) != T(limit)*0.5 || big.Mid() != 0 {
		t.Fatal("large interval", err)
	}
	intervalInvalidInputs[T](t, tiny)
}

func intervalInvalidInputs[T Float](t *testing.T, tiny float64) {
	t.Helper()
	for _, tc := range []struct {
		a, b         float64
		name, reason string
	}{
		{math.NaN(), math.Inf(1), "a", "must be finite"},
		{math.Inf(-1), 1, "a", "must be finite"},
		{0, math.Inf(1), "b", "must be finite"},
		{0, math.NaN(), "b", "must be finite"},
		{2, 1, "b", "must be greater than a"},
		{1, 1, "b", "must be greater than a"},
		{0, tiny, "b", "the half width of the interval is 0 in this type"},
	} {
		_, err := NewInterval(T(tc.a), T(tc.b))
		want := &InvalidInputError{Name: tc.name, Reason: tc.reason}
		if !reflect.DeepEqual(err, want) || !errors.Is(err, ErrInvalidInput) {
			t.Fatalf("NewInterval(%v, %v): %v, want %v", tc.a, tc.b, err, want)
		}
	}
	iv := IntervalUnit[T]()
	if !isNaN(iv.FromUnit(T(math.NaN()))) || !isNaN(iv.ToUnit(T(math.NaN()))) {
		t.Fatal("NaN map input")
	}
}

// The Rust interval unit tests read no fixtures. Replay the interval inputs of eval.
func TestIntervalFixtureReplay(t *testing.T) {
	replayInterval[float64](t, "eval.tsv")
	replayInterval[float32](t, "eval_f32.tsv")
}

func replayInterval[T Float](t *testing.T, name string) {
	t.Helper()
	table, err := fixture.Read("testdata/fixtures/" + name)
	if err != nil {
		t.Fatal(err)
	}
	worst := 0.0
	for i, row := range table.Rows {
		read := func(name string) T {
			v, ok, readErr := fixture.Float(row[table.Col(name)])
			if readErr != nil || !ok {
				t.Fatalf("row %d column %s: %v", i, name, readErr)
			}
			return T(v)
		}
		iv, err := NewInterval(read("a"), read("b"))
		if err != nil {
			t.Fatal(err)
		}
		v := read("t")
		got := iv.FromUnit(iv.ToUnit(v))
		// Bound the round trip in coordinate units, including map cancellation.
		bound := read("k") * epsilon[T]() * (abs(v) + abs(iv.Mid()) + iv.HalfWidth())
		units := float64(abs(got-v) / bound)
		if !isFinite(got) || units > 1 {
			t.Fatalf("%s row %d: round trip %v, want %v (%g bounds)", name, i, got, v, units)
		}
		worst = math.Max(worst, units)
		if iv.FromUnit(-1) != iv.A() || iv.FromUnit(1) != iv.B() || iv.ToUnit(iv.A()) != -1 || iv.ToUnit(iv.B()) != 1 {
			t.Fatalf("%s row %d: endpoints", name, i)
		}
	}
	t.Logf("%s: %d interval rows, largest round-trip error %.6g bounds", name, len(table.Rows), worst)
}

func TestIntervalFloatHelpers(t *testing.T) {
	intervalFloatHelpers[float32](t)
	intervalFloatHelpers[float64](t)
}

func intervalFloatHelpers[T Float](t *testing.T) {
	t.Helper()
	if is32[T]() != (epsilon[T]() == T(0x1p-23)) || fromF64[T](0.1) != T(float64(0.1)) || fromUsize[T](1<<24) != T(1<<24) || toF64(T(0.5)) != 0.5 {
		t.Fatal("conversions and epsilon")
	}
	negzero, nan := T(math.Copysign(0, -1)), T(math.NaN())
	if isSignNegative(abs(negzero)) || copysign(T(2), negzero) != -2 || sqrt(T(4)) != 2 || exp(T(0)) != 1 || sin(T(0)) != 0 || cos(T(0)) != 1 || acos(T(1)) != 0 {
		t.Fatal("math wrappers")
	}
	if !isNaN(nan) || isFinite(T(math.Inf(1))) || !isFinite(T(1)) || !isSignNegative(negzero) {
		t.Fatal("flags")
	}
	intervalFloatOrder(t, nan, negzero)
}

func intervalFloatOrder[T Float](t *testing.T, nan, negzero T) {
	t.Helper()
	if fmin(nan, T(2)) != 2 || fmax(T(1), nan) != 1 || !isNaN(fmin(nan, nan)) || !isNaN(fmax(nan, nan)) || fmin(T(1), T(2)) != 1 || fmax(T(1), T(2)) != 2 {
		t.Fatal("NaN and ordering")
	}
	if !isSignNegative(fmin(negzero, T(0))) || isSignNegative(fmax(T(0), negzero)) {
		t.Fatal("equal values keep the first sign")
	}
}

func TestIntervalInputChecks(t *testing.T) {
	oversized := make([]float32, 4098)
	oversized[0] = float32(math.NaN())
	for _, tc := range []struct{ got, want error }{
		{checkFinite("x", math.NaN()), &InvalidInputError{Name: "x", Reason: "must be finite"}},
		{checkSlice("out", 0), &EmptySliceError{Name: "out"}},
		{checkSlice("out", 4098), &TooLargeError{Name: "out", Value: 4098, Max: 4097}},
		{checkValues("values", []float64{math.Inf(1)}), &InvalidInputError{Name: "values", Reason: "every value must be finite"}},
		{checkValues("values", []float32{}), &EmptySliceError{Name: "values"}},
		{checkValues("values", make([]float32, 4098)), &TooLargeError{Name: "values", Value: 4098, Max: 4097}},
		{checkValues("values", oversized), &TooLargeError{Name: "values", Value: 4098, Max: 4097}},
		{checkLen("out", 2, 3), &LengthMismatchError{Name: "out", Expected: 3, Found: 2}},
		{checkMinLen("work", 2, 3), &SliceTooShortError{Name: "work", Needed: 3, Found: 2}},
	} {
		if fmt.Sprintf("%#v", tc.got) != fmt.Sprintf("%#v", tc.want) {
			t.Fatalf("got %v, want %v", tc.got, tc.want)
		}
	}
	if checkFinite("x", 1.0) != nil || checkSlice("out", 4097) != nil || checkValues("values", []float32{1}) != nil || checkLen("out", 2, 2) != nil || checkMinLen("work", 3, 2) != nil {
		t.Fatal("valid input rejected")
	}
}

func TestIntervalSubnormalWidth(t *testing.T) {
	intervalSubnormalWidth[float32](t, math.SmallestNonzeroFloat32)
	intervalSubnormalWidth[float64](t, math.SmallestNonzeroFloat64)
}

func intervalSubnormalWidth[T Float](t *testing.T, tiny float64) {
	t.Helper()
	// Half of one subnormal step rounds to zero; two steps have a valid half width.
	iv, err := NewInterval(T(0), T(2*tiny))
	if err != nil || iv.Mid() != T(tiny) || iv.HalfWidth() != T(tiny) {
		t.Fatal("smallest positive half width", err)
	}
	if iv.FromUnit(0) != T(tiny) || iv.ToUnit(T(tiny)) != 0 {
		t.Fatal("subnormal middle map")
	}
	_, err = NewInterval(T(-tiny), T(tiny))
	want := &InvalidInputError{Name: "b", Reason: "the half width of the interval is 0 in this type"}
	if !reflect.DeepEqual(err, want) {
		t.Fatalf("rounded half width: %v, want %v", err, want)
	}
}
