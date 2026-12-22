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
// "--- SKIP: " line at the start of a line. Subtests are indented. For
// each failed one it keeps the last tailLines lines of its output, as the
// output file is gone once the next package runs and serial is all a
// booted run leaves.
type tally struct {
	pass, skip int
	failed     []string
	tails      [][]string
	last       []string
}

// A tail line is clipped at tailBytes so one long line cannot flood
// serial.
const tailLines, tailBytes = 20, 200

// failedOutput: the kept output of the first eight failed, each line
// after "  | ", which no record starts with. A package that failed with
// no test by name, as a TestMain that exits, has the end of its output.
func (t tally) failedOutput() string {
	tails := t.tails
	if len(tails) == 0 {
		tails = [][]string{t.last}
	}
	var b strings.Builder
	for i, lines := range tails {
		if i == 8 {
			break
		}
		for _, l := range lines {
			if b.Len() > 0 {
				b.WriteByte('\n')
			}
			b.WriteString("  | " + l)
		}
	}
	return b.String()
}

func clip(line string) string {
	line = strings.TrimRight(line, "\r\n")
	if len(line) > tailBytes {
		line = line[:tailBytes]
	}
	return strings.ToValidUTF8(line, "?")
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
	// block: the output since the "=== RUN" of the last top level test;
	// a subtest run is part of the block of its parent.
	var block []string
	for {
		line, err := br.ReadString('\n')
		if name, ok := strings.CutPrefix(line, "=== RUN   "); ok && !strings.Contains(name, "/") {
			block = block[:0]
		}
		if line != "" {
			if len(block) == tailLines {
				block = append(block[:0], block[1:]...)
			}
			block = append(block, clip(line))
		}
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
				t.tails = append(t.tails, append([]string(nil), block...))
			}
		}
		if err != nil {
			t.last = block
			return t, nil
		}
	}
}
