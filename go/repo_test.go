package cheb

import (
	"io/fs"
	"os"
	"path/filepath"
	"testing"
)

// repoRoot finds the parent folder of the folder that holds go.mod.
func repoRoot(t testing.TB) string {
	t.Helper()
	dir, err := os.Getwd()
	if err != nil {
		t.Fatal(err)
	}
	for {
		if _, err := os.Stat(filepath.Join(dir, "go.mod")); err == nil {
			return filepath.Dir(dir)
		}
		parent := filepath.Dir(dir)
		if parent == dir {
			t.Fatal("go.mod not found")
		}
		dir = parent
	}
}

// repoPath returns the path of a repository file. A missing file fails the
// test when RICEMATH_REPO_TESTS is 1. Else the test is skipped.
func repoPath(t testing.TB, rel string) string {
	t.Helper()
	path := filepath.Join(repoRoot(t), filepath.FromSlash(rel))
	if _, err := os.Stat(path); err != nil {
		if os.Getenv("RICEMATH_REPO_TESTS") == "1" {
			t.Fatalf("%s: missing (%s)", rel, path)
		}
		t.Skipf("%s: not in a clone of the repository", rel)
	}
	return path
}

func repoFile(t *testing.T, rel string) []byte {
	t.Helper()
	data, err := os.ReadFile(repoPath(t, rel)) //nolint:gosec // Tests supply the path.
	if err != nil {
		t.Fatal(err)
	}
	return data
}

func repoDir(t *testing.T, rel string) fs.FS {
	t.Helper()
	return os.DirFS(repoPath(t, rel))
}
