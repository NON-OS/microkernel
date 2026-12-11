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

// The file check of go_proof: a file written, read, sought, renamed and
// truncated on vfs_pool.
package main

import (
	"bytes"
	"errors"
	"fmt"
	"io"
	"io/fs"
	"os"
	"path/filepath"
)

func files() (bool, string) {
	dir := filepath.Join(os.TempDir(), fmt.Sprintf("go-proof-%d", os.Getpid()))
	if err := os.MkdirAll(dir, 0o755); err != nil {
		return false, "mkdir: " + err.Error()
	}
	defer os.RemoveAll(dir)
	name := filepath.Join(dir, "data.bin")
	want := bytes.Repeat([]byte("NONOS-go "), 20000) // 180000 bytes: several reads and writes
	if err := os.WriteFile(name, want, 0o644); err != nil {
		return false, "write: " + err.Error()
	}
	got, err := os.ReadFile(name)
	if err != nil {
		return false, "read: " + err.Error()
	}
	if !bytes.Equal(got, want) {
		return false, fmt.Sprintf("read back %d bytes, wrote %d", len(got), len(want))
	}
	fi, err := os.Stat(name)
	if err != nil || fi.Size() != int64(len(want)) || fi.IsDir() {
		return false, fmt.Sprintf("stat: %v %v", fi, err)
	}
	f, err := os.OpenFile(name, os.O_RDWR, 0)
	if err != nil {
		return false, "open: " + err.Error()
	}
	if _, err := f.Seek(9, io.SeekStart); err != nil {
		return false, "seek: " + err.Error()
	}
	buf := make([]byte, 5)
	if _, err := io.ReadFull(f, buf); err != nil || string(buf) != "NONOS" {
		return false, fmt.Sprintf("read at 9: %q %v", buf, err)
	}
	f.Close()
	if _, err := os.OpenFile(name, os.O_CREATE|os.O_EXCL|os.O_WRONLY, 0o644); !errors.Is(err, fs.ErrExist) {
		return false, fmt.Sprintf("O_EXCL on an existing file: %v", err)
	}
	moved := filepath.Join(dir, "moved.bin")
	if err := os.Rename(name, moved); err != nil {
		return false, "rename: " + err.Error()
	}
	if _, err := os.Stat(name); !errors.Is(err, fs.ErrNotExist) {
		return false, fmt.Sprintf("old name after rename: %v", err)
	}
	if err := os.Truncate(moved, 100); err != nil {
		return false, "truncate: " + err.Error()
	}
	if fi, err := os.Stat(moved); err != nil || fi.Size() != 100 {
		return false, fmt.Sprintf("size after truncate: %v %v", fi, err)
	}
	return true, fmt.Sprintf("%d bytes round-tripped through vfs_pool", len(want))
}
