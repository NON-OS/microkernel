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

// The file time check of go_proof: the go tool marks a cache entry used
// by its modification time.
package main

import (
	"fmt"
	"os"
	"path/filepath"
	"syscall"
	"time"
)

func fileTimes() (bool, string) {
	dir, err := scratch("times")
	if err != nil {
		return false, "mkdir: " + err.Error()
	}
	defer os.RemoveAll(dir)
	name := filepath.Join(dir, "entry")
	if err := os.WriteFile(name, nil, 0o644); err != nil {
		return false, "write: " + err.Error()
	}
	then := time.Date(2026, 1, 2, 3, 4, 5, 678e6, time.UTC)
	if err := os.Chtimes(name, time.Time{}, then); err != nil {
		return false, "chtimes: " + err.Error()
	}
	fi, err := os.Stat(name)
	if err != nil || !fi.ModTime().Equal(then) {
		return false, fmt.Sprintf("modification time set to %v reads %v %v", then, fi, err)
	}
	access := then.Add(-time.Hour)
	if err := os.Chtimes(name, access, time.Time{}); err != nil {
		return false, "chtimes: " + err.Error()
	}
	fi, err = os.Stat(name)
	if err != nil || !fi.ModTime().Equal(then) {
		return false, fmt.Sprintf("modification time left out reads %v %v", fi, err)
	}
	st, ok := fi.Sys().(*syscall.Stat_t)
	if !ok {
		return false, fmt.Sprintf("stat carries %T, not the stat record", fi.Sys())
	}
	if got := time.Unix(0, int64(st.Atime)); !got.Equal(access) {
		return false, fmt.Sprintf("access time set to %v reads %v", access, got)
	}
	return true, "both times set to the millisecond, a time left out stays"
}
