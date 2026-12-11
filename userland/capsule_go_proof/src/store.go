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

// Two checks of what the go tool asks of vfs_pool past reading and
// writing: a whole-file lock between handles, and a rename onto a file
// that exists. times.go holds the third, the times of a file.
package main

import (
	"errors"
	"fmt"
	"io/fs"
	"os"
	"path/filepath"
	"syscall"
)

// scratch makes a directory of its own for one check.
func scratch(name string) (string, error) {
	dir := filepath.Join(os.TempDir(), fmt.Sprintf("go-proof-%s-%d", name, os.Getpid()))
	return dir, os.MkdirAll(dir, 0o755)
}

func locks() (bool, string) {
	dir, err := scratch("lock")
	if err != nil {
		return false, "mkdir: " + err.Error()
	}
	defer os.RemoveAll(dir)
	var fds [3]int
	for i := range fds {
		f, err := os.OpenFile(filepath.Join(dir, "lock"), os.O_RDWR|os.O_CREATE, 0o644)
		if err != nil {
			return false, "open: " + err.Error()
		}
		defer f.Close()
		fds[i] = int(f.Fd())
	}
	try := func(i, how int) error { return syscall.Flock(fds[i], how|syscall.LOCK_NB) }
	if err := try(0, syscall.LOCK_EX); err != nil {
		return false, "exclusive on a free file: " + err.Error()
	}
	if err := try(1, syscall.LOCK_SH); err != syscall.EWOULDBLOCK {
		return false, fmt.Sprintf("shared beside an exclusive lock: %v", err)
	}
	if err := try(0, syscall.LOCK_UN); err != nil {
		return false, "unlock: " + err.Error()
	}
	if err := errors.Join(try(1, syscall.LOCK_SH), try(2, syscall.LOCK_SH)); err != nil {
		return false, "two shared locks: " + err.Error()
	}
	if err := try(0, syscall.LOCK_EX); err != syscall.EWOULDBLOCK {
		return false, fmt.Sprintf("exclusive beside two shared locks: %v", err)
	}
	return true, "exclusive keeps a handle out, shared is shared, an unlock lets in"
}

func replaces() (bool, string) {
	dir, err := scratch("rename")
	if err != nil {
		return false, "mkdir: " + err.Error()
	}
	defer os.RemoveAll(dir)
	from, to := filepath.Join(dir, "new"), filepath.Join(dir, "old")
	if err := errors.Join(os.WriteFile(from, []byte("new"), 0o644), os.WriteFile(to, []byte("old"), 0o644)); err != nil {
		return false, "write: " + err.Error()
	}
	if err := os.Rename(from, to); err != nil {
		return false, "rename onto a file: " + err.Error()
	}
	got, err := os.ReadFile(to)
	if _, gone := os.Stat(from); err != nil || string(got) != "new" || !errors.Is(gone, fs.ErrNotExist) {
		return false, fmt.Sprintf("after the rename: %q %v, old name %v", got, err, gone)
	}
	sub := filepath.Join(dir, "sub")
	if err := os.Mkdir(sub, 0o755); err != nil {
		return false, "mkdir: " + err.Error()
	}
	if err := os.Rename(to, sub); err == nil {
		return false, "a file renamed onto a directory was not refused"
	}
	return true, "a file moved onto a file takes its place, onto a directory is refused"
}
