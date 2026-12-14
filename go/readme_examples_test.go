package cheb

import (
	"fmt"
	"os"
	"os/exec"
	"path/filepath"
	"strings"
	"testing"
)

// runGoProgram runs ./name in the temporary module and returns what it prints.
func runGoProgram(t *testing.T, module, name string) string {
	t.Helper()
	cmd := exec.Command("go", "run", "./"+name) //nolint:gosec // The arguments are fixed by this test.
	cmd.Dir = module
	cmd.Env = append(os.Environ(), "GOWORK=off", "GOFLAGS=-mod=mod", "GOPROXY=off")
	out, err := cmd.CombinedOutput()
	if err != nil {
		t.Fatalf("go run %s: %v\n%s", name, err, out)
	}
	return string(out)
}

// piecesProgram makes one program in which each piece is a function. It prints a line of
// three dashes after each piece.
func piecesProgram(pieces []string) string {
	var src strings.Builder
	src.WriteString("package main\n\nimport (\n\t\"fmt\"\n\n\tcheb \"ricemath.com/cheb\"\n)\n\nvar _ = cheb.Version\n\n")
	for i, piece := range pieces {
		fmt.Fprintf(&src, "func piece%d() {\n%s\n}\n\n", i, piece)
	}
	src.WriteString("func main() {\n")
	for i := range pieces {
		fmt.Fprintf(&src, "\tpiece%d()\n\tfmt.Println(\"---\")\n", i)
	}
	src.WriteString("}\n")
	return src.String()
}

// TestReadmeExamplesRun runs each Go block of go/README.md that a text block follows.
// A block with a package clause is a program. Any other block is a piece of a program.
// The pieces share one generated program. Each output must equal its text block.
func TestReadmeExamplesRun(t *testing.T) {
	if _, err := exec.LookPath("go"); err != nil {
		t.Skip("the go tool is not on the path")
	}
	here, err := filepath.Abs(".")
	if err != nil {
		t.Fatal(err)
	}
	module := t.TempDir()
	path := "ricemath.com/" + "cheb"
	mod := fmt.Sprintf("module docrun\n\ngo 1.24\n\nrequire %s v0.0.0\n\n"+"re"+"place %s => %s\n", path, path, here)
	if err := os.WriteFile(filepath.Join(module, "go.mod"), []byte(mod), 0o600); err != nil {
		t.Fatal(err)
	}
	write := func(name, text string) {
		if err := os.MkdirAll(filepath.Join(module, name), 0o750); err != nil {
			t.Fatal(err)
		}
		if err := os.WriteFile(filepath.Join(module, name, "main.go"), []byte(text), 0o600); err != nil {
			t.Fatal(err)
		}
	}
	blocks := goDocBlocks(readModuleFile(t, "README.md"))
	var pieces, pieceWant []string
	programs := 0
	for i := 0; i+1 < len(blocks); i++ {
		code, want := blocks[i], blocks[i+1]
		if code.language != "go" || want.language != "text" {
			continue
		}
		if !strings.Contains(code.text, "package main") {
			pieces = append(pieces, code.text)
			pieceWant = append(pieceWant, want.text)
			continue
		}
		name := fmt.Sprintf("prog%d", programs)
		programs++
		write(name, code.text)
		if got := runGoProgram(t, module, name); got != want.text {
			t.Errorf("README.md line %d: program printed %q, the page shows %q", code.line, got, want.text)
		}
	}
	if programs < 2 || len(pieces) < 30 {
		t.Fatalf("want at least 2 programs and 30 pieces, got %d and %d", programs, len(pieces))
	}
	write("pieces", piecesProgram(pieces))
	got := strings.Split(runGoProgram(t, module, "pieces"), "---\n")
	for i, want := range pieceWant {
		if got[i] != want {
			t.Errorf("README.md example %d printed %q, the page shows %q", i+1, got[i], want)
		}
	}
}
