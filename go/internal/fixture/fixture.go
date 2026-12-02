// Package fixture reads the shared, generated reference tables.
package fixture

import (
	"fmt"
	"os"
	"strconv"
	"strings"
)

// Table holds the column names and the unparsed fields of each row.
type Table struct {
	Columns []string
	Rows    [][]string
}

// Read reads a tab-separated table, omitting comment lines.
func Read(path string) (*Table, error) {
	data, err := os.ReadFile(path) //nolint:gosec // Tests supply the fixture path.
	if err != nil {
		return nil, err
	}
	table := &Table{}
	for i, line := range strings.Split(strings.TrimSuffix(string(data), "\n"), "\n") {
		line = strings.TrimSuffix(line, "\r")
		if strings.HasPrefix(line, "#") {
			continue
		}
		fields := strings.Split(line, "\t")
		if table.Columns == nil {
			if line == "" {
				return nil, fmt.Errorf("%s: empty header", path)
			}
			table.Columns = fields
		} else {
			if len(fields) != len(table.Columns) {
				return nil, fmt.Errorf("%s:%d: got %d fields, want %d", path, i+1, len(fields), len(table.Columns))
			}
			table.Rows = append(table.Rows, fields)
		}
	}
	if table.Columns == nil {
		return nil, fmt.Errorf("%s: missing header", path)
	}
	return table, nil
}

// Col returns the index of name, or -1 when it is absent.
func (t *Table) Col(name string) int {
	for i, col := range t.Columns {
		if col == name {
			return i
		}
	}
	return -1
}

// Float parses a number. A dash denotes an absent value.
func Float(field string) (v float64, ok bool, err error) {
	if field == "-" {
		return 0, false, nil
	}
	v, err = strconv.ParseFloat(field, 64)
	return v, err == nil, err
}

// Floats parses a separated list. A dash denotes an absent list.
func Floats(field, sep string) ([]float64, error) {
	if field == "-" {
		return nil, nil
	}
	fields := strings.Split(field, sep)
	values := make([]float64, len(fields))
	for i, item := range fields {
		value, err := strconv.ParseFloat(item, 64)
		if err != nil {
			return nil, err
		}
		values[i] = value
	}
	return values, nil
}
