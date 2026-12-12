// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

package main

import (
	"os"
	"strings"
)

// readSkips reads the packages left out, "PATH REASON" a line, which the
// first round of the runner prints as SKIP records. No file, no skips.
func readSkips(file string) [][2]string {
	if file == "" {
		return nil
	}
	var out [][2]string
	for _, line := range strings.Split(string(must(os.ReadFile(file))), "\n") {
		if path, why, ok := strings.Cut(line, " "); ok {
			out = append(out, [2]string{path, why})
		}
	}
	return out
}

// dropTests takes out of f the tests drop.txt of std names for path.
func dropTests(std, path string, f *funcs) {
	drop := map[string]bool{}
	for _, line := range strings.Split(string(must(os.ReadFile(std+"/drop.txt"))), "\n") {
		if fields := strings.Fields(line); len(fields) > 1 && fields[0] == path {
			drop[fields[1]] = true
		}
	}
	kept := f.Tests[:0]
	for _, t := range f.Tests {
		if !drop[t] {
			kept = append(kept, t)
		}
	}
	f.Tests = kept
}
