package cheb

import (
	"fmt"
	"os"
	"os/exec"
	"path/filepath"
	"regexp"
	"strings"
	"testing"
)

// docExample is a Go block of README.md and the text block after it.
type docExample struct{ code, want string }

func readmeExamples(t *testing.T) []docExample {
	t.Helper()
	text := readModuleFile(t, "README.md")
	pair := regexp.MustCompile("(?s)```go\n((?:(?!```).)*)```\n\n```text\n((?:(?!```).)*)```")
	var out []docExample
	for _, m := range pair.FindAllStringSubmatch(text, -1) {
		out = append(out, docExample{m[1], m[2]})
	}
	return out
}

// TestReadmeExamplesRun builds every example of README.md, runs it and compares the output with the block after it.
// A block that starts with "package main" is a whole program. Any other block is the body of func main.
func TestReadmeExamplesRun(t *testing.T) {
	if _, err := exec.LookPath("go"); err != nil {
		t.Skip("the go tool is not on the path")
	}
	examples := readmeExamples(t)
	if len(examples) < 40 {
		t.Fatalf("want at least 40 examples in README.md, got %d", len(examples))
	}
	dir, err := os.MkdirTemp(".", "_doccheck")
	if err != nil {
		t.Fatal(err)
	}
	defer os.RemoveAll(dir)
	var bodies, cases strings.Builder
	bodies.WriteString("package main\n\nimport (\n\t\"fmt\"\n\t\"os\"\n\n\tcheb \"ricemath.com/cheb\"\n)\n\n")
	whole := map[int]string{}
	for i, ex := range examples {
		if strings.HasPrefix(ex.code, "package main") {
			whole[i] = ex.code
			continue
		}
		fmt.Fprintf(&bodies, "func example%d() {\n%s}\n\n", i, ex.code)
		fmt.Fprintf(&cases, "\tcase \"%d\":\n\t\texample%d()\n", i, i)
	}
	bodies.WriteString("func main() {\n\tswitch os.Args[1] {\n" + cases.String() + "\t}\n}\n\nvar _ = fmt.Sprint\nvar _ = cheb.Version\n")
	if err := os.WriteFile(filepath.Join(dir, "main.go"), []byte(bodies.String()), 0o600); err != nil {
		t.Fatal(err)
	}
	bin := filepath.Join(dir, "examples.bin")
	if out, err := exec.Command("go", "build", "-o", bin, "./"+dir).CombinedOutput(); err != nil {
		t.Fatalf("build of the examples failed: %v\n%s", err, out)
	}
	for i, ex := range examples {
		var got []byte
		if code, ok := whole[i]; ok {
			sub := filepath.Join(dir, fmt.Sprintf("whole%d", i))
			if err := os.MkdirAll(sub, 0o750); err != nil {
				t.Fatal(err)
			}
			if err := os.WriteFile(filepath.Join(sub, "main.go"), []byte(code), 0o600); err != nil {
				t.Fatal(err)
			}
			got, err = exec.Command("go", "run", "./"+sub).Output()
		} else {
			got, err = exec.Command(bin, fmt.Sprint(i)).Output()
		}
		if err != nil {
			t.Errorf("example %d did not run: %v\n%s", i, err, ex.code)
			continue
		}
		if string(got) != ex.want {
			t.Errorf("example %d prints\n%s\nthe page shows\n%s\ncode:\n%s", i, got, ex.want, ex.code)
		}
	}
}

// TestReadmeHasEveryFunctionSection checks that each public function has its own section with all parts.
func TestReadmeHasEveryFunctionSection(t *testing.T) {
	text := readModuleFile(t, "README.md")
	names := []string{"ChebyshevPointsFirst", "ChebyshevPointsSecond", "NewInterval", "IntervalUnit", "Interval.A", "Interval.B", "Interval.Mid",
		"Interval.HalfWidth", "Interval.FromUnit", "Interval.ToUnit", "ValuesToCoeffs", "CoeffsToValues", "ValuesFirstToCoeffs", "CoeffsToValuesFirst",
		"EvalSeries", "EvalSeriesOn", "BarycentricWeightsSecond", "BarycentricWeightsFirst", "BarycentricEval", "BarycentricEvalFirst",
		"BarycentricDerivative", "BarycentricDerivativeFirst", "FromFn", "FromFnAdaptive", "Derivative", "Integral", "DefiniteIntegral",
		"DerivativeAt", "DerivativeN", "IntegralBetween", "ClenshawCurtisWeights", "FejerWeights", "SeriesAdd", "SeriesMultiply",
		"SeriesMultiplyX", "SeriesFromMonomial", "SeriesToMonomial", "SeriesQuotient", "SeriesCompose", "HessenbergEigenvalues", "Roots",
		"SeriesExtrema", "Version"}
	parts := []string{"**In plain words:**", "**Call:**", "**Inputs:**", "**Result:**", "**Errors:**", "**Example:**", "**Method:**"}
	for _, name := range names {
		_, rest, ok := strings.Cut(text, "\n### `"+name+"`\n")
		if !ok {
			t.Errorf("README.md has no section for %s", name)
			continue
		}
		section, _, _ := strings.Cut(rest, "\n### ")
		for _, part := range parts {
			if !strings.Contains(section, part) {
				t.Errorf("section %s lacks %s", name, part)
			}
		}
	}
	for _, line := range []string{"<!-- user-page -->", "https://justanyone.com", "## Release notes"} {
		if !strings.Contains(text, line) {
			t.Errorf("README.md lacks %q", line)
		}
	}
}
