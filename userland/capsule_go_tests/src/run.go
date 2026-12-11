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
	"errors"
	"os"
	"os/exec"
	"path/filepath"
	"time"
)

// run starts the test binary of the package in a fresh copy of its directory
// and emits its records, ending with its GOTEST-END.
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
	cmd.Env = append(os.Environ(), "HOME="+dir, "TMPDIR=/tmp", "GOROOT=", "ZONEINFO="+zoneinfo)
	out, err := cmd.StdoutPipe()
	if err != nil {
		emit("GOTEST-END %s crash exit=-1 secs=0 pipe: %v", p.path, err)
		return
	}
	// A panic and the fatal errors of the runtime go to standard error: on the
	// same pipe they reach the tail of the crash record.
	cmd.Stderr = cmd.Stdout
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
