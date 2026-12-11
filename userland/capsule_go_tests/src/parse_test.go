// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.
//
// You should have received a copy of the GNU Affero General Public License
// along with this program. If not, see <https://www.gnu.org/licenses/>.

package main

import (
	"bufio"
	"io"
	"strings"
	"testing"
)

// A line longer than any buffer must not end the reading: the binary
// verdict comes after it.
func TestParseReadsPastALongLine(t *testing.T) {
	long := strings.Repeat("x", 3<<20)
	for _, verdict := range []string{"PASS", "FAIL"} {
		out := "=== RUN   TestBig\n" + long + "\n--- " + verdict + ": TestBig (0.00s)\n" + verdict + "\n"
		s := parse("p", strings.NewReader(out))
		if s.final != verdict {
			t.Errorf("%s: final verdict %q, want %q", verdict, s.final, verdict)
		}
		if want := map[string]int{"PASS": 0, "FAIL": 1}[verdict]; s.failed != want {
			t.Errorf("%s: %d failed, want %d", verdict, s.failed, want)
		}
	}
}

// The last line counts without a line end, as a crash can leave it.
func TestParseLastLineWithoutEnd(t *testing.T) {
	if s := parse("p", strings.NewReader("--- PASS: TestA (0.00s)\nPASS")); s.final != "PASS" {
		t.Errorf("final verdict %q, want PASS", s.final)
	}
}

func TestReadLineCutsAtLineKeep(t *testing.T) {
	in := strings.Repeat("a", lineKeep+5000) + "\nnext\n"
	br := bufio.NewReaderSize(strings.NewReader(in), 4096)
	first, err := readLine(br)
	if err != nil || len(first) != lineKeep {
		t.Fatalf("first line: %d bytes, %v; want %d bytes", len(first), err, lineKeep)
	}
	if second, err := readLine(br); err != nil || second != "next" {
		t.Fatalf("second line %q, %v; want \"next\"", second, err)
	}
	if _, err := readLine(br); err != io.EOF {
		t.Fatalf("after the last line: %v, want io.EOF", err)
	}
}
