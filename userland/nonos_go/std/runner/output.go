// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

package main

import (
	"bufio"
	"os"
	"strings"
)

// tally counts the top level results go test -v prints for a package:
// tests, fuzz targets and examples, each a "--- PASS: ", "--- FAIL: " or
// "--- SKIP: " line at the start of a line. Subtests are indented.
type tally struct {
	pass, skip int
	failed     []string
}

// failedNames: the first eight failed names, then how many more.
func (t tally) failedNames() string {
	var b strings.Builder
	for i, n := range t.failed {
		if i == 8 {
			b.WriteString(" and more")
			break
		}
		b.WriteString(" " + n)
	}
	if len(t.failed) == 0 {
		b.WriteString(" no test by name")
	}
	return b.String()
}

func readOutput(name string) (tally, error) {
	var t tally
	f, err := os.Open(name)
	if err != nil {
		return t, err
	}
	defer f.Close()
	br := bufio.NewReader(f)
	for {
		line, err := br.ReadString('\n')
		if rest, ok := strings.CutPrefix(line, "--- "); ok {
			word, name, _ := strings.Cut(rest, ": ")
			name, _, _ = strings.Cut(name, " ")
			switch word {
			case "PASS":
				t.pass++
			case "SKIP":
				t.skip++
			case "FAIL":
				t.failed = append(t.failed, name)
			}
		}
		if err != nil {
			return t, nil
		}
	}
}
