package cheb

import (
	"errors"
	"fmt"
	"math"
	"os"
	"strconv"
	"strings"
	"testing"
)

func remezBound(s string) float64 {
	switch s {
	case "pi":
		return math.Pi
	case "pi/2":
		return math.Pi / 2
	}
	v, err := strconv.ParseFloat(s, 64)
	if err != nil {
		panic(err)
	}
	return v
}

func remezOpts(tol float64) MinimaxOptions[float64] {
	return MinimaxOptions[float64]{Tol: tol, MaxIter: 60}
}

func runRemezRow(kind string, a, b float64, n int, iv Interval[float64]) ([]float64, MinimaxResult[float64], error) {
	c, work := make([]float64, n+1), make([]float64, 7*(n+2)+2)
	var r MinimaxResult[float64]
	var err error
	o := remezOpts(1e-8)
	switch kind {
	case "exp":
		r, err = Minimax(math.Exp, a, b, n, o, c, work)
	case "sin":
		r, err = Minimax(math.Sin, a, b, n, o, c, work)
	case "exp_rel":
		r, err = MinimaxWeighted(math.Exp, func(x float64) float64 { return math.Exp(-x) }, iv, n, o, c, work)
	case "monomial":
		r, err = Minimax(func(x float64) float64 { return math.Pow(x, float64(n+1)) }, a, b, n, o, c, work)
	case "abs":
		r, err = Minimax(math.Abs, a, b, n, o, c, work)
	default:
		err = fmt.Errorf("unknown row %s", kind)
	}
	return c, r, err
}

func TestMinimaxOracleRows(t *testing.T) {
	data, err := os.ReadFile(repoPath(t, "tests/data/remez.tsv"))
	if err != nil {
		t.Fatal(err)
	}
	rows := 0
	for _, line := range strings.Split(strings.TrimSpace(string(data)), "\n") {
		if strings.HasPrefix(line, "#") {
			continue
		}
		checkRemezRow(t, line)
		rows++
	}
	if rows != 29 {
		t.Fatalf("%d rows, want 29", rows)
	}
}

func checkRemezRow(t *testing.T, line string) {
	t.Helper()
	f := strings.Split(line, "\t")
	a, b := remezBound(f[1]), remezBound(f[2])
	n, err := strconv.Atoi(f[3])
	if err != nil {
		t.Fatal(err)
	}
	eRef, err := strconv.ParseFloat(f[4], 64)
	if err != nil {
		t.Fatal(err)
	}
	iv, err := NewInterval(a, b)
	if err != nil {
		t.Fatal(err)
	}
	c, r, err := runRemezRow(f[0], a, b, n, iv)
	if err != nil {
		t.Fatalf("%s: %v", line, err)
	}
	slack := 1e-8*eRef + 5e-14
	if r.LevelledError > eRef+slack || r.MaxError < eRef-slack ||
		math.Abs(r.LevelledError-eRef) > 2e-8*eRef+5e-14 {
		t.Fatalf("%s: %+v", line, r)
	}
	for k, s := range strings.Split(f[5], ",") {
		if s == "" {
			continue
		}
		want, perr := strconv.ParseFloat(s, 64)
		if perr != nil {
			t.Fatal(perr)
		}
		if math.Abs(c[k]-want) > 1e-7*eRef+5e-14 {
			t.Fatalf("%s: c[%d] %v vs %v", line, k, c[k], want)
		}
	}
}

func TestMinimaxAbsAndLimits(t *testing.T) {
	c, work := make([]float64, 3), make([]float64, 30)
	r, err := Minimax(math.Abs, -1, 1, 2, remezOpts(1e-9), c, work)
	if err != nil || math.Abs(r.LevelledError-0.125) > 1e-9 || math.Abs(c[0]-0.625) > 1e-8 {
		t.Fatalf("%v %+v %v", err, r, c)
	}
	c50, w50 := make([]float64, MaxDegree+1), make([]float64, 7*(MaxDegree+2)+2)
	r, err = Minimax(math.Exp, -1, 1, MaxDegree, DefaultMinimaxOptions[float64](), c50, w50)
	// Rounding noise decides which stop rule fires first; both mean the limit of float64 is reached.
	if err != nil || r.LevelledError > 1e-12 || r.MaxError > 1e-13 {
		t.Fatalf("%v %+v", err, r)
	}
	c4, w4 := make([]float32, 5), make([]float32, 7*6+2)
	r32, err := Minimax(func(x float32) float32 { return float32(math.Exp(float64(x))) }, -1, 1, 4,
		DefaultMinimaxOptions[float32](), c4, w4)
	if err != nil || math.Abs(float64(r32.LevelledError)-0.0005466676) > 2e-6 {
		t.Fatalf("%v %+v", err, r32)
	}
}

func TestMinimaxInvalidInput(t *testing.T) {
	c, work := make([]float64, 3), make([]float64, 100)
	d := DefaultMinimaxOptions[float64]()
	_, err := Minimax(math.Exp, 0, 1, 51, d, c, work)
	var tl *TooLargeError
	if !errors.As(err, &tl) || tl.Name != "degree" {
		t.Fatalf("degree: %v", err)
	}
	if _, err = Minimax(math.Exp, 1, 1, 2, d, c, work); !errors.Is(err, ErrInvalidInput) {
		t.Fatalf("interval: %v", err)
	}
	if _, err = Minimax(math.Exp, 0, 1, 2, remezOpts(0), c, work); !errors.Is(err, ErrInvalidInput) {
		t.Fatalf("tol: %v", err)
	}
	if _, err = Minimax(math.Exp, 0, 1, 2, remezOpts(1e-3).withIter(0), c, work); !errors.Is(err, ErrInvalidInput) {
		t.Fatalf("max_iter: %v", err)
	}
	if _, err = Minimax(math.Exp, 0, 1, 3, d, c, work); !errors.Is(err, ErrLengthMismatch) {
		t.Fatalf("coeffs: %v", err)
	}
	if _, err = Minimax(math.Exp, 0, 1, 2, d, c, work[:5]); !errors.Is(err, ErrSliceTooShort) {
		t.Fatalf("work: %v", err)
	}
	if _, err = MinimaxWorkLen(51); !errors.Is(err, ErrTooLarge) {
		t.Fatalf("work len: %v", err)
	}
	nanF := func(x float64) float64 {
		if x > 0.5 {
			return math.NaN()
		}
		return x
	}
	if _, err = Minimax(nanF, 0, 1, 2, d, c, work); !errors.Is(err, ErrInvalidInput) {
		t.Fatalf("f: %v", err)
	}
	iv, ivErr := NewInterval(0.0, 1.0)
	if ivErr != nil {
		t.Fatal(ivErr)
	}
	zero := func(float64) float64 { return 0 }
	if _, err = MinimaxWeighted(math.Exp, zero, iv, 2, d, c, work); !errors.Is(err, ErrInvalidInput) {
		t.Fatalf("w: %v", err)
	}
	if n, err := MinimaxWorkLen(2); err != nil || n != 30 {
		t.Fatalf("work len 2: %d %v", n, err)
	}
}

func (o MinimaxOptions[T]) withIter(n int) MinimaxOptions[T] { o.MaxIter = n; return o }

func ExampleMinimax() {
	coeffs, work := make([]float64, 3), make([]float64, 30)
	r, err := Minimax(math.Abs, -1, 1, 2, MinimaxOptions[float64]{Tol: 1e-9, MaxIter: 60}, coeffs, work)
	fmt.Printf("%v %.4f %.4f\n", err, r.LevelledError, coeffs[0])
	// Output: <nil> 0.1250 0.6250
}
