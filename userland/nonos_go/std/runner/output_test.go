// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

package main

import (
	"fmt"
	"os"
	"path/filepath"
	"strings"
	"testing"
)

func tallyOf(t *testing.T, out string) tally {
	t.Helper()
	name := filepath.Join(t.TempDir(), "go-std.out")
	if err := os.WriteFile(name, []byte(out), 0o644); err != nil {
		t.Fatal(err)
	}
	got, err := readOutput(name)
	if err != nil {
		t.Fatal(err)
	}
	return got
}

func TestFailedTailIsItsOwnLastLines(t *testing.T) {
	var b strings.Builder
	b.WriteString("=== RUN   TestOk\n    ok_test.go:1: noise of a pass\n--- PASS: TestOk (0.00s)\n")
	b.WriteString("=== RUN   TestBad\n")
	for i := range 30 {
		fmt.Fprintf(&b, "    bad_test.go:%d: line %d\n", i, i)
	}
	b.WriteString("--- FAIL: TestBad (1.00s)\nFAIL\n")
	got := tallyOf(t, b.String())
	if len(got.tails) != 1 || len(got.tails[0]) != tailLines {
		t.Fatalf("tails = %q, want one of %d lines", got.tails, tailLines)
	}
	tail := got.tails[0]
	if tail[0] != "    bad_test.go:11: line 11" || tail[tailLines-1] != "--- FAIL: TestBad (1.00s)" {
		t.Errorf("tail runs %q to %q", tail[0], tail[tailLines-1])
	}
}

func TestFailedTailLeavesOutTheTestBefore(t *testing.T) {
	got := tallyOf(t, "=== RUN   TestOk\n    ok_test.go:1: noise\n--- PASS: TestOk (0.00s)\n"+
		"=== RUN   TestBad\n    bad_test.go:1: why\n--- FAIL: TestBad (0.00s)\n")
	if len(got.tails) != 1 || len(got.tails[0]) != 3 || got.tails[0][0] != "=== RUN   TestBad" {
		t.Errorf("tails = %q, want the block of TestBad alone", got.tails)
	}
}

func TestFailedTailKeepsItsSubtests(t *testing.T) {
	got := tallyOf(t, "=== RUN   TestA\n    a_test.go:1: before\n=== RUN   TestA/sub\n"+
		"    a_test.go:2: in sub\n    --- FAIL: TestA/sub (0.00s)\n--- FAIL: TestA (0.00s)\n")
	if len(got.tails) != 1 || len(got.tails[0]) != 6 || got.tails[0][1] != "    a_test.go:1: before" {
		t.Errorf("tails = %q, want the block of TestA from its own run", got.tails)
	}
}

func TestFailedOutputLinesStartNoRecord(t *testing.T) {
	got := tallyOf(t, "=== RUN   TestX\nFAIL x (exit 1)\nSUMMARY total 1\n--- FAIL: TestX (0.00s)\n")
	for _, l := range strings.Split(got.failedOutput(), "\n") {
		if !strings.HasPrefix(l, "  | ") {
			t.Errorf("line %q is not after the tail mark", l)
		}
	}
}

func TestFailedTailLongLineClipped(t *testing.T) {
	got := tallyOf(t, "=== RUN   TestL\n"+strings.Repeat("x", 5000)+"\n--- FAIL: TestL (0.00s)\n")
	if n := len(got.tails[0][1]); n != tailBytes {
		t.Errorf("long line kept at %d bytes, want %d", n, tailBytes)
	}
}

func TestFailedWithNoTestByNameHasTheEnd(t *testing.T) {
	got := tallyOf(t, "=== RUN   TestOk\n--- PASS: TestOk (0.00s)\nmain: setup went wrong\nexit status 3")
	if out := got.failedOutput(); !strings.HasSuffix(out, "  | main: setup went wrong\n  | exit status 3") {
		t.Errorf("output = %q, want the end of the output", out)
	}
}

func TestPassedPackageKeepsNoTail(t *testing.T) {
	got := tallyOf(t, "=== RUN   TestOk\n    ok_test.go:1: log\n--- PASS: TestOk (0.00s)\nPASS\n")
	if got.pass != 1 || len(got.tails) != 0 || len(got.failed) != 0 {
		t.Errorf("tally = %+v, want one pass and no tail", got)
	}
}
