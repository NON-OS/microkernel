// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

package main

import (
	"archive/zip"
	"io/fs"
	"os"
	"path/filepath"
	"regexp"
	"sort"
	"strings"
)

// relPath is a string of a test file that names a path from the package
// directory: "../testdata/e.txt", "./internal/x/testdata/*_good".
var relPath = regexp.MustCompile(`"(\.\.?/[^"\s]*)"`)

// refsOf answers the files and directories the tests of a package name
// outside the package directory and its testdata: a glob or a missing
// name stands for the directory it is in. Each stays inside GOROOT/src:
// at most depth, the elements of the import path, directories up.
func refsOf(dir string, depth int, files []string) []string {
	seen := map[string]bool{}
	for _, f := range files {
		data, err := os.ReadFile(filepath.Join(dir, f))
		if err != nil {
			fail("%v", err)
		}
		for _, m := range relPath.FindAllStringSubmatch(string(data), -1) {
			lit, _, _ := strings.Cut(m[1], "*")
			rel := filepath.Clean(filepath.FromSlash(lit))
			for rel != "." && rel != ".." {
				if _, err := os.Stat(filepath.Join(dir, rel)); err == nil {
					break
				}
				rel = filepath.Dir(rel)
			}
			top := strings.Split(filepath.ToSlash(rel), "/")
			ups := 0
			for ups < len(top) && top[ups] == ".." {
				ups++
			}
			// A directory above the package is the tree around it, never
			// carried whole: a test names it as a path to walk or print.
			inside := ups <= depth && ups < len(top)
			if rel == "." || top[0] == "testdata" || !inside {
				continue
			}
			seen[rel] = true
		}
	}
	var out []string
	for rel := range seen {
		out = append(out, rel)
	}
	sort.Strings(out)
	return out
}

// addTree adds a file, or every regular file under a directory, as member
// and the path under it.
func addTree(z *zip.Writer, name, member string) {
	err := filepath.WalkDir(name, func(f string, d fs.DirEntry, err error) error {
		if err != nil || !d.Type().IsRegular() {
			return err
		}
		rel := must(filepath.Rel(name, f))
		add(z, f, strings.TrimSuffix(member+"/"+filepath.ToSlash(rel), "/."))
		return nil
	})
	if err != nil {
		fail("%v", err)
	}
}
