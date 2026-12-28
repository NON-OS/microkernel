// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

// Command go-std runs the tests of a batch of standard library packages,
// built into this one program by ../gen, one package after another, and
// prints one record a package: RUN, then PASS, FAIL or a CRASH that the
// next resume reports, a BATCH line where a batch of about 240 s stops,
// and a SUMMARY line that ends "(batch K)", K its batch of batches.txt.
// It is run as go-std, go-std N or go-std resume; GO_STD_ROOT names the
// directory of its files (default /tmp), GO_STD_BATCH_SECONDS the length
// of a batch.
package main

import (
	"fmt"
	"os"
	"strconv"
	"strings"
	"time"
)

const batchSeconds = 240

// batch, set by build.sh, names the files: two batches share no place.
var batch = "0"

// console is the standard output the program started with: the records go
// there, the output of the tests to a file.
var console = os.Stdout

func record(format string, a ...any) {
	fmt.Fprintf(console, "\n"+format+"\n", a...)
}

func main() {
	code := runAll()
	exiting = true
	os.Exit(code)
}

func runAll() int {
	root := os.Getenv("GO_STD_ROOT")
	if root == "" {
		root = "/tmp"
	}
	// A test that starts its own binary again starts this program: it
	// is refused, by its arguments or by the mark its parent left in the
	// environment, and never runs the batch a second time.
	again := os.Getenv("GO_STD_RUNNING") != ""
	for _, a := range os.Args[1:] {
		again = again || strings.HasPrefix(a, "-test.")
	}
	if again || os.Setenv("GO_STD_RUNNING", "1") != nil {
		record("go-std: a test started this program again, which go-std does not serve")
		return 2
	}
	pl := &place{at: root + "/go-std-" + batch + ".at", done: root + "/go-std-" + batch + ".done"}
	resume := len(os.Args) == 2 && os.Args[1] == "resume"
	if _, err := os.Stat(pl.done); resume && err == nil {
		// The summary the mark keeps, said again: the run that said it may
		// have ended past its share of the serial console.
		if line := keptSummary(pl.done); line != "" {
			record("%s", line)
		} else {
			record("SUMMARY already complete in this boot (batch %s)", batch)
		}
		return 0
	}
	from, first := 0, true
	switch {
	case resume:
		from, first = pl.resume()
	case len(os.Args) == 2:
		n, err := strconv.Atoi(os.Args[1])
		if err != nil || n < 0 || n > len(packages) {
			record("go-std: usage: go-std [resume | N], N from 0 to %d", len(packages))
			return 2
		}
		from = n
	case len(os.Args) > 2:
		record("go-std: usage: go-std [resume | N], N from 0 to %d", len(packages))
		return 2
	}
	if !resume {
		if err := os.Remove(pl.done); err != nil && !os.IsNotExist(err) {
			record("go-std: could not clear %s: %v", pl.done, err)
			return 2
		}
	}
	for i := 0; first && i < len(skips); i++ {
		record("SKIP %s: %s", skips[i].path, skips[i].why)
	}
	setUpTesting()
	span := batchSeconds * time.Second
	if n, err := strconv.Atoi(os.Getenv("GO_STD_BATCH_SECONDS")); err == nil && n >= 0 {
		span = time.Duration(n) * time.Second
	}
	began := time.Now()
	for i := from; i < len(packages); i++ {
		p := &packages[i]
		if i > from && time.Since(began) >= span {
			pl.mark(i, 'n')
			record("BATCH stops before %d %s: run go-std resume", i, p.Path)
			return 0
		}
		record("RUN %d %s", i, p.Path)
		pl.mark(i, 'r')
		ok, why, tails := run(p, root)
		if ok {
			pl.counts[cPass]++
			record("PASS %s (%s)", p.Path, why)
		} else {
			pl.counts[cFail]++
			record("FAIL %s (%s)", p.Path, why)
			if tails != "" {
				record("%s", tails)
			}
		}
	}
	pl.mark(len(packages), 'd')
	summary := fmt.Sprintf("SUMMARY total %d pass %d fail %d crash %d timeout 0 skip %d (batch %s)",
		len(packages)+len(skips), pl.counts[cPass], pl.counts[cFail], pl.counts[cCrash], len(skips), batch)
	record("%s", summary)
	if err := os.WriteFile(pl.done, []byte(summary+"\n"), 0o644); err != nil {
		record("DONE mark not written: %v", err)
	}
	if pl.counts[cFail]+pl.counts[cCrash] != 0 {
		return 1
	}
	return 0
}

// keptSummary is the SUMMARY line the done mark at path keeps, or "" for a
// mark that keeps none.
func keptSummary(path string) string {
	text, err := os.ReadFile(path)
	if err != nil {
		return ""
	}
	line, _, _ := strings.Cut(string(text), "\n")
	if !strings.HasPrefix(line, "SUMMARY total ") {
		return ""
	}
	return line
}
