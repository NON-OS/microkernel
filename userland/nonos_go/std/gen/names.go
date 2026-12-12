// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

package main

import (
	"fmt"
	"io/fs"
	"os"
	"path/filepath"
	"strings"
)

// internalName is the name an internal test file takes in its package:
// one that is not a test file and keeps the GOOS and GOARCH constraint of
// its name. go/build reads the last one or two elements of a name of two
// or more, after _test is cut: a name of one element ("js_test.go") has
// none, so it takes an element after it; a longer one keeps its tail and
// takes one before.
func internalName(f string) string {
	base := strings.TrimSuffix(f, "_test.go")
	if !strings.Contains(base, "_") {
		return base + "_nonosstd.go"
	}
	return "nonosstd_" + base + ".go"
}

// embedTestdata: the external tests of a package that embed files read
// them from testdata beside them, so P/nonosx gets the testdata of P.
func embedTestdata(replace map[string]string, dir string, xtests []string) {
	embeds := false
	for _, f := range xtests {
		data, err := os.ReadFile(filepath.Join(dir, f))
		if err != nil {
			fail("%v", err)
		}
		embeds = embeds || strings.Contains(string(data), "//go:embed")
	}
	td := filepath.Join(dir, "testdata")
	if _, err := os.Stat(td); !embeds || err != nil {
		return
	}
	err := filepath.WalkDir(td, func(name string, d fs.DirEntry, err error) error {
		if err != nil || !d.Type().IsRegular() {
			return err
		}
		replace[filepath.Join(dir, "nonosx", must(filepath.Rel(dir, name)))] = name
		return nil
	})
	if err != nil {
		fail("%v", err)
	}
}

// linkOf is the link package that lists a package: one under the parent
// of its last internal element, the tree that may import it, or the
// top-level nonosstdlink for a package anyone may import.
func linkOf(path string) string {
	elems := strings.Split(path, "/")
	for i := len(elems) - 1; i > 0; i-- {
		if elems[i] == "internal" {
			return strings.Join(elems[:i], "/") + "/nonosstdlink"
		}
	}
	return "nonosstdlink"
}

// writeLinks writes the list of each link package into out and names it
// in the overlay, and answers the link packages in order.
func writeLinks(replace map[string]string, src, out string, pkgs []pkgTests) []string {
	var links []string
	byLink := map[string][]pkgTests{}
	for _, p := range pkgs {
		l := linkOf(p.Path)
		if byLink[l] == nil {
			links = append(links, l)
		}
		byLink[l] = append(byLink[l], p)
	}
	for i, l := range links {
		file := filepath.Join(out, fmt.Sprintf("link%d.go", i))
		if err := os.WriteFile(file, emitLink(byLink[l]), 0o644); err != nil {
			fail("%v", err)
		}
		replace[filepath.Join(src, filepath.FromSlash(l), "zz_list.go")] = file
	}
	return links
}
