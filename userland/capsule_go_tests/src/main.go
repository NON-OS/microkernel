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

// go_tests runs the tests of the Go standard library on NONOS: one test binary
// per package, each a signed program in the development image store
// (/capsules/go_tests/<name>.elf), started as this program child the
// way `go test` starts it, in a copy of the directory of its package.
//
// /go_tests/index lists the packages of this image, one per line: the import
// path and the file name the files share of the package. /go_tests/<name>.zip
// holds the directory of the package: its files and its testdata.
//
// Every result is one line on the serial console, short enough to be one
// write, so no other output splits it:
//
//	GOTEST-START <pkg>
//	GOTEST <pkg> PASS|FAIL|SKIP <test> [<first line of the reason>]
//	GOTEST-OUT <pkg> <a line of a failing test output>
//	GOTEST-END <pkg> ok|FAIL|timeout|crash exit=<code> secs=<n>
//	GOTEST-DONE packages=<n>
package main

import (
	"fmt"
	"os"
	"strings"
	"time"
	"unicode/utf8"
)

const (
	indexPath = "/go_tests/index"
	zipDir    = "/go_tests"
	binDir    = "/capsules/go_tests"
	workRoot  = "/tmp/gotest"
	// zoneinfo is the time zone database, which the time package reads
	// through ZONEINFO: NONOS has no /usr/share/zoneinfo.
	zoneinfo = "/go_tests/zoneinfo.zip"

	// testTimeout is the limit of the test binary (-test.timeout), after
	// which it panics with the running tests' stacks; killAfter is how
	// long the runner waits beyond it before it ends the child itself.
	testTimeout = 20 * time.Minute
	killAfter   = testTimeout + 2*time.Minute

	// lineMax keeps a record within one 256-byte console write.
	lineMax = 240
	// outKeep is how many lines of the output of a failing test are shown.
	outKeep = 40
)

type pkg struct {
	path string // import path
	name string // the name its files share in the store
}

// storeWait bounds how long the runner waits for the files of the store: the
// file service answers before it has laid out every entry of the store.
const storeWait = 5 * time.Minute

func main() {
	start := time.Now()
	for {
		if _, err := os.Stat(indexPath); err == nil || time.Since(start) > storeWait {
			break
		}
		time.Sleep(500 * time.Millisecond)
	}
	emit("GOTEST-STORE waited=%dms", time.Since(start).Milliseconds())
	pkgs, err := readIndex(indexPath)
	if err != nil {
		emit("GOTEST-DONE packages=0 error=%s", err)
		os.Exit(1)
	}
	for _, p := range pkgs {
		run(p)
	}
	emit("GOTEST-DONE packages=%d", len(pkgs))
}

func readIndex(path string) ([]pkg, error) {
	b, err := os.ReadFile(path)
	if err != nil {
		return nil, err
	}
	var out []pkg
	for _, line := range strings.Split(string(b), "\n") {
		f := strings.Fields(line)
		if len(f) == 0 {
			continue
		}
		if len(f) != 2 {
			return nil, fmt.Errorf("index line %q", line)
		}
		out = append(out, pkg{path: f[0], name: f[1]})
	}
	return out, nil
}

// emit writes one record, cut to lineMax bytes on a rune boundary.
func emit(format string, args ...any) {
	s := fmt.Sprintf(format, args...)
	s = strings.ReplaceAll(s, "\n", " ")
	if len(s) > lineMax {
		s = s[:lineMax]
		for !utf8.ValidString(s) {
			s = s[:len(s)-1]
		}
	}
	os.Stdout.WriteString(s + "\n")
}
