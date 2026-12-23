// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

package main

import (
	"flag"
	"fmt"
	"internal/gostdlist"
	"internal/runtime/exithook"
	"os"
	"path/filepath"
	"reflect"
	"runtime"
	"testing"
	"testing/internal/testdeps"
)

// pkg is one package of the batch: what go test would put in its main.
type pkg = gostdlist.Pkg

// skip is a package the selection left out, with the reason.
type skip struct{ path, why string }

// exiting is set once the program itself ends: then os.Exit ends it.
var exiting bool

// setUpTesting gives every package the flags go test gives it with -short
// and -v, and makes an os.Exit of a test or of a TestMain end only the
// goroutine that called it, so the next package still runs.
func setUpTesting() {
	testing.Init()
	for name, value := range map[string]string{"test.short": "true", "test.v": "true", "test.timeout": "10m"} {
		if err := flag.Set(name, value); err != nil {
			record("go-std: flag %s: %v", name, err)
			os.Exit(2)
		}
	}
	flag.CommandLine.Parse(nil)
	stayHook()
}

func stayHook() {
	exithook.Add(exithook.Hook{RunOnFailure: true, F: func() {
		if exiting {
			return
		}
		// The hook is taken off the list while it runs, and the list is
		// held until the goroutine ends: it is put back from another.
		go stayHook()
		runtime.Goexit()
	}})
}

// run runs the tests of p in its unpacked directory under root, with the
// output of the tests in root/go-std-K.out, and answers the verdict, what
// the record says of it and, for a failure, the tails of the failed.
func run(p *pkg, root string) (bool, string, string) {
	work := filepath.Join(root, "go-std-"+batch)
	if err := unpack(p.Path, work); err != nil {
		return false, "the package directory was not written: " + err.Error(), ""
	}
	if err := os.Chdir(filepath.Join(work, filepath.FromSlash(p.Path))); err != nil {
		return false, err.Error(), ""
	}
	outName := filepath.Join(root, "go-std-"+batch+".out")
	out, err := os.Create(outName)
	if err != nil {
		return false, "the test output file was not written: " + err.Error(), ""
	}
	keepOut, keepErr := os.Stdout, os.Stderr
	os.Stdout, os.Stderr = out, out
	code := runM(p)
	os.Stdout, os.Stderr = keepOut, keepErr
	out.Close()
	t, err := readOutput(outName)
	if err != nil {
		return false, "the test output was not read back: " + err.Error(), ""
	}
	if code == 0 {
		return true, fmt.Sprintf("%d passed, %d skipped", t.pass, t.skip), ""
	}
	return false, fmt.Sprintf("exit %d, %d passed, %d skipped, failed:%s", code, t.pass, t.skip, t.failedNames()), t.failedOutput()
}

// runM is what the main of go test does for p, in a goroutine of its own
// that an os.Exit of its TestMain ends; the exit code is the one m keeps.
func runM(p *pkg) int {
	testdeps.ImportPath = p.Path
	m := testing.MainStart(testdeps.TestDeps{}, p.Tests, nil, p.Fuzz, p.Examples)
	done := make(chan struct{})
	go func() {
		defer close(done)
		if p.Main != nil {
			p.Main(m)
		} else {
			m.Run()
		}
	}()
	<-done
	return int(reflect.ValueOf(m).Elem().FieldByName("exitCode").Int())
}
