package cheb

import (
	"fmt"
	"io/fs"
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
	data := repoFile(t, "docs/go.md")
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

var readmeSections = []string{
	"# cheb, for Go", "## Install", "## Quick start", "## Functions", "## Errors", "## Number types",
	"## Accuracy", "## Release notes", "## Help", "## Technical notes",
}

func readModuleFile(t *testing.T, name string) string {
	t.Helper()
	data, err := fs.ReadFile(os.DirFS("."), name)
	if err != nil {
		t.Fatal(err)
	}
	return string(data)
}

func TestReadmeSectionsInOrder(t *testing.T) {
	text := "\n" + readModuleFile(t, "README.md")
	pos := 0
	for _, heading := range readmeSections {
		i := strings.Index(text[pos:], "\n"+heading+"\n")
		if i < 0 {
			t.Fatalf("README.md lacks %q after offset %d", heading, pos)
		}
		pos += i + 1 + len(heading)
	}
	if !strings.Contains(text, "[![Go Reference](https://pkg.go.dev/badge/ricemath.com/cheb.svg)](https://pkg.go.dev/ricemath.com/cheb)") {
		t.Error("README.md lacks the Go Reference badge")
	}
}

// readmeBody drops the lines up to and including func main, and its closing brace.
func readmeBody(program string) string {
	_, body, _ := strings.Cut(program, "func main() {\n")
	body = strings.TrimSuffix(strings.TrimRight(body, "\n"), "}")
	return strings.ReplaceAll(strings.TrimPrefix(body, "\t"), "\n\t", "\n")
}

func TestReadmeHoldsTheFirstExample(t *testing.T) {
	text := readModuleFile(t, "README.md")
	source := readModuleFile(t, "example_test.go")
	marked := regexp.MustCompile(`(?ms)^\t// docs:start\n((?:.*?\n)??)\t// docs:end\n\s*// Output:\n((?:\t//[^\n]*\n)+)`)
	first := marked.FindStringSubmatch(source)
	if first == nil {
		t.Fatal("example_test.go has no marked example")
	}
	_, example, ok := strings.Cut(text, "\n## Quick start\n")
	if !ok {
		t.Fatal("README.md lacks the Quick start section")
	}
	blocks := goDocBlocks(example)
	if len(blocks) < 2 || blocks[0].language != "go" || blocks[1].language != "text" {
		t.Fatal("README.md Example needs a go block and a text block")
	}
	want := strings.TrimPrefix(strings.ReplaceAll(first[1], "\n\t", "\n"), "\t")
	if got := readmeBody(blocks[0].text); strings.TrimSpace(got) != strings.TrimSpace(want) {
		t.Errorf("README.md Go block differs from the example:\n%s\nwant:\n%s", got, want)
	}
	var output strings.Builder
	for _, line := range strings.Split(strings.TrimSuffix(first[2], "\n"), "\n") {
		output.WriteString(strings.TrimPrefix(line, "\t// ") + "\n")
	}
	blocks[1].line += strings.Count(text[:len(text)-len(example)], "\n")
	if err := compareDocOutput(blocks[1], output.String()); err != nil {
		t.Error(strings.Replace(err.Error(), "docs/go.md", "go/README.md", 1))
	}
}

func TestModuleDocLinks(t *testing.T) {
	link := regexp.MustCompile(`\]\(([^)\s]+)\)`)
	for _, name := range []string{"README.md", "INSTALL.md", "CONTRIBUTING.md"} {
		for _, m := range link.FindAllStringSubmatch(readModuleFile(t, name), -1) {
			target := m[1]
			if strings.HasPrefix(target, "https://") {
				continue
			}
			if strings.HasPrefix(target, "#") && name == "README.md" {
				// An anchor inside the page.
				continue
			}
			if strings.Contains(target, ":") || strings.HasPrefix(target, "/") || strings.HasPrefix(target, "#") {
				t.Errorf("%s: link %q is not relative or https", name, target)
				continue
			}
			if _, err := os.Stat(target); err != nil {
				t.Errorf("%s: link %q: %v", name, target, err)
			}
		}
	}
}

func TestChangelogTopVersion(t *testing.T) {
	text := readModuleFile(t, "CHANGELOG.md")
	m := regexp.MustCompile(`(?m)^## \[([^\]]+)\]`).FindStringSubmatch(text)
	if m == nil {
		t.Fatal("CHANGELOG.md has no version entry")
	}
	if m[1] != Version {
		t.Errorf("CHANGELOG.md top version %q, want %q", m[1], Version)
	}
	if !strings.Contains(text, "`go/v<version>`") {
		t.Error("CHANGELOG.md does not name the tag form go/v<version>")
	}
}

func TestNoReplaceLine(t *testing.T) {
	module := "ricemath.com/" + "cheb"
	old := "github.com/ricemath/ricemath-cheb" + "-rust/go"
	replace := regexp.MustCompile(`replace\s+` + regexp.QuoteMeta(module))
	entries, err := os.ReadDir(".")
	if err != nil {
		t.Fatal(err)
	}
	for _, entry := range entries {
		name := entry.Name()
		text := strings.HasSuffix(name, ".md") || strings.HasSuffix(name, ".go") || name == "go.mod"
		if entry.IsDir() || !text {
			continue
		}
		content := readModuleFile(t, name)
		if replace.MatchString(content) || strings.Contains(content, old) {
			t.Errorf("%s names a replace line or the old module path", name)
		}
	}
}
