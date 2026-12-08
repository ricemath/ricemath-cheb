package cheb

import (
	"fmt"
	"os"
	"regexp"
	"strings"
	"testing"
)

type docBlock struct {
	language, text string
	line           int
}

func goDocBlocks(text string) []docBlock {
	fences := regexp.MustCompile("(?m)^```([^\\n]*)\\n((?:[\\s\\S]*?\\n)??)```$")
	matches := fences.FindAllStringSubmatchIndex(text, -1)
	blocks := make([]docBlock, 0, len(matches))
	for _, match := range matches {
		blocks = append(blocks, docBlock{
			language: text[match[2]:match[3]],
			text:     text[match[4]:match[5]],
			line:     strings.Count(text[:match[4]], "\n") + 1,
		})
	}
	return blocks
}

func compareDocOutput(block docBlock, want string) error {
	gotLines, wantLines := strings.Split(block.text, "\n"), strings.Split(want, "\n")
	for i := 0; i < max(len(gotLines), len(wantLines)); i++ {
		got, expected := "<missing>", "<missing>"
		if i < len(gotLines) {
			got = gotLines[i]
		}
		if i < len(wantLines) {
			expected = wantLines[i]
		}
		if got != expected {
			return fmt.Errorf("docs/go.md:%d: got %q, want %q", block.line+i, got, expected)
		}
	}
	return nil
}

func readGoDoc(t *testing.T) string {
	t.Helper()
	data, err := os.ReadFile("../docs/go.md")
	if err != nil {
		t.Fatal(err)
	}
	return string(data)
}

func TestDocsGoHoldsTheExample(t *testing.T) {
	text := readGoDoc(t)
	sourceBytes, err := os.ReadFile("example_test.go")
	if err != nil {
		t.Fatal(err)
	}
	source := string(sourceBytes)
	marked := regexp.MustCompile(`(?ms)^\t// docs:start\n((?:.*?\n)??)\t// docs:end\n\s*// Output:\n((?:\t//[^\n]*\n)+)`)
	examples := marked.FindAllStringSubmatch(source, -1)
	if len(examples) != 2 {
		t.Fatalf("want two marked examples, got %d", len(examples))
	}
	blocks := goDocBlocks(text)
	var output strings.Builder
	for _, example := range examples {
		code := strings.TrimPrefix(strings.ReplaceAll(example[1], "\n\t", "\n"), "\t")
		found := false
		for _, block := range blocks {
			found = found || (block.language == "go" && block.text == code)
		}
		if !found {
			t.Errorf("docs/go.md lacks Go block:\n%s", code)
		}
		for _, line := range strings.Split(strings.TrimSuffix(example[2], "\n"), "\n") {
			output.WriteString(strings.TrimPrefix(line, "\t// ") + "\n")
		}
	}
	marker := "<!-- expected output of go/example_test.go -->\n"
	_, tail, ok := strings.Cut(text, marker)
	if !ok {
		t.Fatal("docs/go.md lacks expected output marker")
	}
	after := goDocBlocks(tail)
	if len(after) == 0 || after[0].language != "text" {
		t.Fatal("docs/go.md lacks text block after output marker")
	}
	after[0].line += strings.Count(text[:len(text)-len(tail)], "\n")
	if err := compareDocOutput(after[0], output.String()); err != nil {
		t.Error(err)
	}
}

func TestDocsGoNamesEveryFunction(t *testing.T) {
	text := readGoDoc(t)
	names := rustPublicFunctions(t)
	if len(names) != 34 {
		t.Fatalf("want 34 Rust functions, got %d", len(names))
	}
	for _, name := range names {
		var goName strings.Builder
		for _, word := range strings.Split(name, "_") {
			goName.WriteString(strings.ToUpper(word[:1]) + word[1:])
		}
		if !strings.Contains(text, "`"+goName.String()+"`") {
			t.Errorf("docs/go.md lacks %s (Rust %s)", goName.String(), name)
		}
	}
}
