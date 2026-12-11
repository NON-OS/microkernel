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
	"archive/zip"
	"bufio"
	"errors"
	"fmt"
	"io"
	"os"
	"os/exec"
	"path/filepath"
	"strings"
	"time"
	"unicode/utf8"
)

const (
	indexPath = "/go_tests/index"
	zipDir    = "/go_tests"
	binDir    = "/capsules/go_tests"
	workRoot  = "/tmp/gotest"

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

func run(p pkg) {
	emit("GOTEST-START %s", p.path)
	start := time.Now()
	dir := filepath.Join(workRoot, p.name)
	if err := unpack(filepath.Join(zipDir, p.name+".zip"), dir); err != nil {
		emit("GOTEST-END %s crash exit=-1 secs=0 unpack: %v", p.path, err)
		return
	}
	defer os.RemoveAll(dir)

	cmd := exec.Command(filepath.Join(binDir, p.name+".elf"),
		"-test.v", "-test.short", "-test.count=1", "-test.timeout="+testTimeout.String())
	cmd.Dir = dir
	cmd.Env = append(os.Environ(), "HOME="+dir, "TMPDIR=/tmp", "GOROOT=")
	out, err := cmd.StdoutPipe()
	if err != nil {
		emit("GOTEST-END %s crash exit=-1 secs=0 pipe: %v", p.path, err)
		return
	}
	if err := cmd.Start(); err != nil {
		emit("GOTEST-END %s crash exit=-1 secs=0 start: %v", p.path, err)
		return
	}
	timer := time.AfterFunc(killAfter, func() { cmd.Process.Kill() })
	summary := parse(p.path, out)
	err = cmd.Wait()
	timer.Stop()
	secs := int(time.Since(start).Seconds())
	code := 0
	var ee *exec.ExitError
	if errors.As(err, &ee) {
		code = ee.ExitCode()
	} else if err != nil {
		emit("GOTEST-END %s crash exit=-1 secs=%d wait: %v", p.path, secs, err)
		return
	}
	status := "ok"
	switch {
	case summary.timedOut:
		status = "timeout"
	case code == 0 && summary.final == "PASS":
		status = "ok"
	case summary.final == "FAIL" || summary.failed > 0:
		status = "FAIL"
	default:
		// Ended without the verdict of the binary: a panic, a
		// runtime fatal error or an exit from a test.
		status = "crash"
		for _, l := range summary.tail {
			emit("GOTEST-OUT %s %s", p.path, l)
		}
	}
	emit("GOTEST-END %s %s exit=%d secs=%d", p.path, status, code, secs)
}

// unpack extracts the zip at src into dir, refusing names that leave it.
func unpack(src, dir string) error {
	r, err := zip.OpenReader(src)
	if err != nil {
		return err
	}
	defer r.Close()
	if err := os.MkdirAll(dir, 0o755); err != nil {
		return err
	}
	for _, f := range r.File {
		if !filepath.IsLocal(f.Name) {
			return fmt.Errorf("%q leaves the package directory", f.Name)
		}
		dst := filepath.Join(dir, f.Name)
		if f.FileInfo().IsDir() {
			if err := os.MkdirAll(dst, 0o755); err != nil {
				return err
			}
			continue
		}
		if err := os.MkdirAll(filepath.Dir(dst), 0o755); err != nil {
			return err
		}
		if err := extract(f, dst); err != nil {
			return err
		}
	}
	return nil
}

func extract(f *zip.File, dst string) error {
	rc, err := f.Open()
	if err != nil {
		return err
	}
	defer rc.Close()
	w, err := os.Create(dst)
	if err != nil {
		return err
	}
	if _, err := io.Copy(w, rc); err != nil {
		w.Close()
		return err
	}
	return w.Close()
}

type summary struct {
	failed   int
	final    string // the last verdict line of the binary: PASS or FAIL
	timedOut bool
	tail     []string // the last lines, shown when the binary crashes
}

// parse reads the -test.v output of a test binary and emits a record for
// the result of every test. The output of a test is kept until its result, and
// shown when it failed, with what it prints after its result (an example got
// and want) up to the next marker. The reason of a skip is the indented line
// after it.
func parse(path string, r io.Reader) summary {
	var s summary
	sc := bufio.NewScanner(r)
	sc.Buffer(make([]byte, 64<<10), 1<<20)
	pending := map[string][]string{} // output of tests still running
	var current string                // the test the output belongs to
	var skipped string                // a skip waiting for its reason
	var after string                  // a failed test whose trailing output is still shown
	afterLines := 0
	for sc.Scan() {
		line := sc.Text()
		s.tail = append(s.tail, line)
		if len(s.tail) > outKeep {
			s.tail = s.tail[1:]
		}
		trimmed := strings.TrimLeft(line, " ")
		marker := strings.HasPrefix(trimmed, "=== ") || strings.HasPrefix(trimmed, "--- ")
		final := trimmed == "PASS" || trimmed == "FAIL"
		// A failing example prints its got and want after its result, and a
		// the late log lines of failing test can follow it too: shown up to the
		// next marker, at most outKeep lines.
		if after != "" {
			if marker || final {
				after = ""
			} else {
				if afterLines < outKeep {
					emit("GOTEST-OUT %s %s", path, line)
					afterLines++
				}
				continue
			}
		}
		if skipped != "" {
			if !marker && trimmed != "" && trimmed != line {
				emit("GOTEST %s SKIP %s %s", path, skipped, trimmed)
				skipped = ""
				continue
			}
			emit("GOTEST %s SKIP %s (no reason given)", path, skipped)
			skipped = ""
		}
		switch {
		case strings.HasPrefix(trimmed, "=== RUN   "), strings.HasPrefix(trimmed, "=== CONT  "),
			strings.HasPrefix(trimmed, "=== PAUSE "), strings.HasPrefix(trimmed, "=== NAME  "):
			current = strings.TrimSpace(trimmed[10:])
		case strings.HasPrefix(trimmed, "--- PASS: "), strings.HasPrefix(trimmed, "--- FAIL: "),
			strings.HasPrefix(trimmed, "--- SKIP: "):
			name := trimmed[10:]
			if i := strings.LastIndex(name, " ("); i >= 0 {
				name = name[:i]
			}
			switch trimmed[4:8] {
			case "PASS":
				emit("GOTEST %s PASS %s", path, name)
			case "FAIL":
				s.failed++
				emit("GOTEST %s FAIL %s", path, name)
				lines := pending[name]
				if len(lines) > outKeep {
					lines = lines[len(lines)-outKeep:]
				}
				for _, l := range lines {
					emit("GOTEST-OUT %s %s", path, l)
				}
				after, afterLines = name, 0
			case "SKIP":
				// the message of t.Skip comes before the result, as
				// the last output line of the test.
				if why := lastLine(pending[name]); why != "" {
					emit("GOTEST %s SKIP %s %s", path, name, why)
				} else {
					skipped = name
				}
			}
			delete(pending, name)
		case trimmed == "PASS" || trimmed == "FAIL":
			s.final = trimmed
		case strings.HasPrefix(line, "panic: test timed out after"):
			s.timedOut = true
		default:
			if current != "" {
				pending[current] = append(pending[current], line)
				if n := len(pending[current]); n > 4*outKeep {
					pending[current] = pending[current][n-outKeep:]
				}
			}
		}
	}
	if skipped != "" {
		emit("GOTEST %s SKIP %s (no reason given)", path, skipped)
	}
	if err := sc.Err(); err != nil {
		emit("GOTEST-OUT %s reading the test output: %v", path, err)
	}
	return s
}

// lastLine answers the last non-blank line of the output of a test, trimmed.
func lastLine(lines []string) string {
	for i := len(lines) - 1; i >= 0; i-- {
		if t := strings.TrimSpace(lines[i]); t != "" {
			return t
		}
	}
	return ""
}
