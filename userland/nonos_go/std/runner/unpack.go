// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

package main

import (
	"archive/zip"
	_ "embed"
	"io"
	"os"
	"path/filepath"
	"strings"
)

// pack holds the directory of every package of the batch under its
// import path (../gen/pack.go).
//
//go:embed pack.zip
var pack string

// unpack writes the directory of package path under work, after removing
// what work held: one package directory at a time, as go test gives it,
// with the files its tests name around it, each where the tree has it.
func unpack(path, work string) error {
	if err := os.RemoveAll(work); err != nil {
		return err
	}
	z, err := zip.NewReader(strings.NewReader(pack), int64(len(pack)))
	if err != nil {
		return err
	}
	if err := os.MkdirAll(filepath.Join(work, filepath.FromSlash(path)), 0o755); err != nil {
		return err
	}
	for _, f := range z.File {
		rel, ok := strings.CutPrefix(f.Name, path+"/")
		// A member under "//" is one the tests name outside the directory.
		extra := strings.HasPrefix(rel, "/")
		if !ok || !extra && strings.Contains(rel, "/") && !strings.HasPrefix(rel, "testdata/") {
			continue
		}
		name := filepath.Join(work, filepath.FromSlash(path), filepath.FromSlash(strings.TrimPrefix(rel, "/")))
		if err := write(f, name); err != nil {
			return err
		}
	}
	return nil
}

func write(f *zip.File, name string) error {
	if err := os.MkdirAll(filepath.Dir(name), 0o755); err != nil {
		return err
	}
	r, err := f.Open()
	if err != nil {
		return err
	}
	defer r.Close()
	w, err := os.OpenFile(name, os.O_WRONLY|os.O_CREATE|os.O_TRUNC, f.Mode().Perm())
	if err != nil {
		return err
	}
	if _, err := io.Copy(w, r); err != nil {
		w.Close()
		return err
	}
	return w.Close()
}
