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
	"bytes"
	"errors"
	"fmt"
	"io"
	"os"
	"os/exec"
	"strings"
)

// The development image keeps go_proof's signed files in the store; the
// os/exec check starts a second copy of the program from there.
const self = "/capsules/go_proof.elf"

// childArg starts the program as the os/exec check's child.
const childArg = "exec-child"

// childExit is the code the child ends with.
const childExit = 3

// execChild is the child's side: it reads its input to the end, reports
// what it read, its arguments, working directory and one environment
// variable, and exits with childExit.
func execChild() {
	in, err := io.ReadAll(os.Stdin)
	if err != nil {
		fmt.Printf("child: read: %v\n", err)
		os.Exit(1)
	}
	wd, _ := os.Getwd()
	fmt.Printf("child read %d bytes: %q\n", len(in), in)
	fmt.Printf("child args %q wd %q env %q\n", os.Args[1:], wd, os.Getenv("GO_PROOF_CHILD"))
	os.Exit(childExit)
}

// execCheck starts the child with input on a pipe, its output on a pipe,
// a working directory and an extra variable, and checks what it prints
// and the code it ends with.
func execCheck() (bool, string) {
	dir, err := os.MkdirTemp("", "go-proof-exec")
	if err != nil {
		return false, "mkdirtemp: " + err.Error()
	}
	defer os.RemoveAll(dir)
	input := strings.Repeat("NONOS-exec ", 1000)
	cmd := exec.Command(self, childArg, "two words")
	cmd.Dir = dir
	cmd.Env = append(os.Environ(), "GO_PROOF_CHILD=yes")
	cmd.Stdin = strings.NewReader(input)
	out, err := cmd.Output()
	var ee *exec.ExitError
	if !errors.As(err, &ee) || ee.ExitCode() != childExit {
		return false, fmt.Sprintf("run: %v, want exit status %d; output %q", err, childExit, out)
	}
	wantRead := fmt.Sprintf("child read %d bytes", len(input))
	wantArgs := fmt.Sprintf("child args %q wd %q env %q", []string{childArg, "two words"}, dir, "yes")
	if !bytes.Contains(out, []byte(wantRead)) || !bytes.Contains(out, []byte(wantArgs)) {
		return false, fmt.Sprintf("child printed %q", out)
	}
	if _, err := exec.Command("/capsules/no-such-program").Output(); !errors.Is(err, os.ErrNotExist) {
		return false, fmt.Sprintf("a missing program: %v, want not found", err)
	}
	return true, fmt.Sprintf("child ran with %d bytes of input, its arguments, directory and environment, and exited %d", len(input), ee.ExitCode())
}
