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

// The directory check of go_proof: a directory on vfs_pool listed,
// entered and removed with what it holds.
package main

import (
	"errors"
	"fmt"
	"io/fs"
	"os"
	"path/filepath"
	"slices"
)

func dirs() (bool, string) {
	dir := filepath.Join(os.TempDir(), fmt.Sprintf("go-proof-dir-%d", os.Getpid()))
	if err := os.MkdirAll(filepath.Join(dir, "sub"), 0o755); err != nil {
		return false, "mkdir: " + err.Error()
	}
	defer os.RemoveAll(dir)
	for _, n := range []string{"a.txt", "b.txt"} {
		if err := os.WriteFile(filepath.Join(dir, n), []byte(n), 0o644); err != nil {
			return false, "write: " + err.Error()
		}
	}
	ents, err := os.ReadDir(dir)
	if err != nil {
		return false, "readdir: " + err.Error()
	}
	var names []string
	for _, e := range ents {
		n := e.Name()
		if e.IsDir() {
			n += "/"
		}
		names = append(names, n)
	}
	slices.Sort(names)
	if !slices.Equal(names, []string{"a.txt", "b.txt", "sub/"}) {
		return false, fmt.Sprintf("entries %q", names)
	}
	if err := os.Chdir(dir); err != nil {
		return false, "chdir: " + err.Error()
	}
	b, err := os.ReadFile("a.txt")
	os.Chdir("/")
	if err != nil || string(b) != "a.txt" {
		return false, fmt.Sprintf("relative read after chdir: %q %v", b, err)
	}
	if err := os.RemoveAll(dir); err != nil {
		var left []string
		filepath.WalkDir(dir, func(p string, d fs.DirEntry, err error) error {
			if err != nil {
				left = append(left, p+" ("+err.Error()+")")
				return nil
			}
			left = append(left, p)
			return nil
		})
		return false, fmt.Sprintf("removeall: %v; left %q", err, left)
	}
	if _, err := os.Stat(dir); !errors.Is(err, fs.ErrNotExist) {
		return false, fmt.Sprintf("after removeall: %v", err)
	}
	return true, fmt.Sprintf("entries %q, chdir and RemoveAll", names)
}
