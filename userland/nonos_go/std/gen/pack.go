// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

package main

import (
	"archive/zip"
	"io/fs"
	"os"
	"path"
	"path/filepath"
	"time"
)

// packDate is the date of every member: the same pack build after build.
var packDate = time.Date(1980, 1, 1, 0, 0, 0, 0, time.UTC)

// writePack writes the directory of each package as go test runs a test
// in it, the files of the directory and its testdata tree, under the
// import path of the package, and each file or directory its tests name
// by a relative path outside them (Refs) under the import path and "//":
// what the runner unpacks before the package.
func writePack(file string, pkgs []pkgTests) {
	f, err := os.Create(file)
	if err != nil {
		fail("%v", err)
	}
	z := zip.NewWriter(f)
	for _, p := range pkgs {
		entries, err := os.ReadDir(p.Dir)
		if err != nil {
			fail("%v", err)
		}
		for _, e := range entries {
			if e.Type().IsRegular() {
				add(z, filepath.Join(p.Dir, e.Name()), path.Join(p.Path, e.Name()))
			}
		}
		for _, rel := range p.Refs {
			addTree(z, filepath.Join(p.Dir, rel), p.Path+"//"+filepath.ToSlash(rel))
		}
		td := filepath.Join(p.Dir, "testdata")
		if _, err := os.Stat(td); err != nil {
			continue
		}
		err = filepath.WalkDir(td, func(name string, d fs.DirEntry, err error) error {
			if err != nil || !d.Type().IsRegular() {
				return err
			}
			rel := must(filepath.Rel(p.Dir, name))
			add(z, name, path.Join(p.Path, filepath.ToSlash(rel)))
			return nil
		})
		if err != nil {
			fail("%v", err)
		}
	}
	if err := z.Close(); err != nil {
		fail("%v", err)
	}
	if err := f.Close(); err != nil {
		fail("%v", err)
	}
}

func add(z *zip.Writer, name, member string) {
	data, err := os.ReadFile(name)
	if err != nil {
		fail("%v", err)
	}
	info, err := os.Stat(name)
	if err != nil {
		fail("%v", err)
	}
	h := &zip.FileHeader{Name: member, Method: zip.Deflate, Modified: packDate}
	h.SetMode(info.Mode().Perm() | 0o600)
	w, err := z.CreateHeader(h)
	if err != nil {
		fail("%v", err)
	}
	if _, err := w.Write(data); err != nil {
		fail("%v", err)
	}
}
