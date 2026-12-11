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
)

type summary struct {
	failed   int
	final    string // the last verdict line of the binary: PASS or FAIL
	timedOut bool
	tail     []string // the last lines, shown when the binary crashes
}

// parser follows the -test.v output of one test binary.
type parser struct {
	path       string
	s          summary
	pending    map[string][]string // output of tests still running
	current    string              // the test the output belongs to
	skipped    string              // a skip waiting for its reason
	after      string              // a failed test whose trailing output is still shown
	afterLines int
}

// parse reads the -test.v output of a test binary and emits a record for
// the result of every test. The output of a test is kept until its result, and
// shown when it failed, with what it prints after its result (an example
// got and want) up to the next marker. The reason of a skip is the indented line
// after it. The output is read to its end whatever its lines' length: a
// line past lineKeep bytes is cut, and the reading goes on, so the binary
// own verdict at the end is always seen.
func parse(path string, r io.Reader) summary {
	p := parser{path: path, pending: map[string][]string{}}
	br := bufio.NewReaderSize(r, 64<<10)
	for {
		line, err := readLine(br)
		if err != nil {
			if err != io.EOF {
				emit("GOTEST-OUT %s reading the test output: %v", path, err)
			}
			break
		}
		p.line(line)
	}
	if p.skipped != "" {
		emit("GOTEST %s SKIP %s (no reason given)", path, p.skipped)
	}
	return p.s
}

func (p *parser) line(line string) {
	p.s.tail = append(p.s.tail, line)
	if len(p.s.tail) > outKeep {
		p.s.tail = p.s.tail[1:]
	}
	trimmed := strings.TrimLeft(line, " ")
	marker := strings.HasPrefix(trimmed, "=== ") || strings.HasPrefix(trimmed, "--- ")
	final := trimmed == "PASS" || trimmed == "FAIL"
	// A failing example prints its got and want after its result, and a
	// the late log lines of failing test can follow it too: shown up to the
	// next marker, at most outKeep lines.
	if p.after != "" {
		if !marker && !final {
			if p.afterLines < outKeep {
				emit("GOTEST-OUT %s %s", p.path, line)
				p.afterLines++
			}
			return
		}
		p.after = ""
	}
	if p.skipped != "" {
		if !marker && trimmed != "" && trimmed != line {
			emit("GOTEST %s SKIP %s %s", p.path, p.skipped, trimmed)
			p.skipped = ""
			return
		}
		emit("GOTEST %s SKIP %s (no reason given)", p.path, p.skipped)
		p.skipped = ""
	}
	switch {
	case strings.HasPrefix(trimmed, "=== RUN   "), strings.HasPrefix(trimmed, "=== CONT  "),
		strings.HasPrefix(trimmed, "=== PAUSE "), strings.HasPrefix(trimmed, "=== NAME  "):
		p.current = strings.TrimSpace(trimmed[10:])
	case strings.HasPrefix(trimmed, "--- PASS: "), strings.HasPrefix(trimmed, "--- FAIL: "),
		strings.HasPrefix(trimmed, "--- SKIP: "):
		p.result(trimmed)
	case final:
		p.s.final = trimmed
	case strings.HasPrefix(line, "panic: test timed out after"):
		p.s.timedOut = true
	default:
		if p.current != "" {
			p.pending[p.current] = append(p.pending[p.current], line)
			if n := len(p.pending[p.current]); n > 4*outKeep {
				p.pending[p.current] = p.pending[p.current][n-outKeep:]
			}
		}
	}
}
