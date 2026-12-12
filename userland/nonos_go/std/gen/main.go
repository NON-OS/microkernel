// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

// Command gen writes the overlay that builds the tests of a list of
// standard library packages into one program, go-std. The test files of
// package P go into P under names without _test (internal tests) or into
// the new package P/nonosx (external tests), and the program itself,
// the runner in ../runner and the list this command writes, is the
// package testing/nonosstd of the tree. Nothing in GOROOT is written.
//
//	gen GOROOT OUT STD PKG...
//
// STD is userland/nonos_go/std: the runner and the testenv file it adds.
// GOOS and GOARCH of the environment choose the files, as go list does.
package main

import (
	"encoding/json"
	"fmt"
	"os"
	"os/exec"
	"path/filepath"
	"strings"
)

type listed struct {
	ImportPath, Dir, Name     string
	TestGoFiles, XTestGoFiles []string
	Error                     *struct{ Err string }
}

func fail(format string, a ...any) {
	fmt.Fprintf(os.Stderr, "go-std gen: "+format+"\n", a...)
	os.Exit(1)
}

func list(goroot string, pkgs []string) []listed {
	args := append([]string{"list", "-e", "-json=ImportPath,Dir,Name,TestGoFiles,XTestGoFiles,Error"}, pkgs...)
	cmd := exec.Command(filepath.Join(goroot, "bin", "go"), args...)
	cmd.Env = append(os.Environ(), "GOROOT="+goroot, "CGO_ENABLED=0", "GOFLAGS=", "GOTOOLCHAIN=local")
	cmd.Stderr = os.Stderr
	out, err := cmd.Output()
	if err != nil {
		fail("go list: %v", err)
	}
	var all []listed
	dec := json.NewDecoder(strings.NewReader(string(out)))
	for dec.More() {
		var p listed
		if err := dec.Decode(&p); err != nil {
			fail("go list output: %v", err)
		}
		if p.Error != nil {
			fail("%s: %s", p.ImportPath, p.Error.Err)
		}
		all = append(all, p)
	}
	return all
}

func main() {
	if len(os.Args) < 5 {
		fail("usage: gen GOROOT OUT STD PKG...")
	}
	goroot, out, std := os.Args[1], os.Args[2], must(filepath.Abs(os.Args[3]))
	runner := filepath.Join(std, "runner")
	replace := map[string]string{
		filepath.Join(goroot, "src", "internal", "testenv", "zz_nonosstd.go"): filepath.Join(std, "testenv", "zz_nonosstd.go"),
	}
	var pkgs []pkgTests
	for _, p := range list(goroot, os.Args[4:]) {
		t := pkgTests{Path: p.ImportPath, Dir: p.Dir, HasExternal: len(p.XTestGoFiles) > 0}
		for _, f := range p.TestGoFiles {
			replace[filepath.Join(p.Dir, internalName(f))] = filepath.Join(p.Dir, f)
		}
		for _, f := range p.XTestGoFiles {
			replace[filepath.Join(p.Dir, "nonosx", strings.TrimSuffix(f, "_test.go")+".go")] = filepath.Join(p.Dir, f)
		}
		embedTestdata(replace, p.Dir, p.XTestGoFiles)
		t.Refs = refsOf(p.Dir, strings.Count(p.ImportPath, "/")+1, append(p.TestGoFiles, p.XTestGoFiles...))
		t.Internal = funcsOf(p.Dir, p.TestGoFiles)
		t.External = funcsOf(p.Dir, p.XTestGoFiles)
		dropTests(std, p.ImportPath, &t.Internal)
		dropTests(std, p.ImportPath, &t.External)
		if t.Internal.Main != "" && t.External.Main != "" {
			fail("%s: TestMain in both test packages", p.ImportPath)
		}
		pkgs = append(pkgs, t)
	}
	src, abs := filepath.Join(goroot, "src"), must(filepath.Abs(out))
	main := filepath.Join(src, "testing", "nonosstd")
	replace[filepath.Join(src, "internal", "gostdlist", "list.go")] = filepath.Join(std, "list", "list.go")
	links := writeLinks(replace, src, abs, pkgs)
	listFile := filepath.Join(abs, "zz_list.go")
	if err := os.WriteFile(listFile, emitMain(links, readSkips(os.Getenv("GO_STD_SKIPS"))), 0o644); err != nil {
		fail("%v", err)
	}
	replace[filepath.Join(main, "zz_list.go")] = listFile
	packFile := filepath.Join(abs, "pack.zip")
	writePack(packFile, pkgs)
	replace[filepath.Join(main, "pack.zip")] = packFile
	files, err := filepath.Glob(filepath.Join(runner, "*.go"))
	if err != nil || len(files) == 0 {
		fail("no runner sources in %s", runner)
	}
	for _, f := range files {
		replace[filepath.Join(main, filepath.Base(f))] = must(filepath.Abs(f))
	}
	data := must(json.MarshalIndent(map[string]any{"Replace": replace}, "", " "))
	if err := os.WriteFile(filepath.Join(out, "overlay.json"), data, 0o644); err != nil {
		fail("%v", err)
	}
}

func must[T any](v T, err error) T {
	if err != nil {
		fail("%v", err)
	}
	return v
}
