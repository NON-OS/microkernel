// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

package main

import (
	"go/ast"
	"go/doc"
	"go/parser"
	"go/token"
	"path/filepath"
	"sort"
	"unicode"
	"unicode/utf8"
)

// example is an example go test runs: one with an output comment.
type example struct {
	Name, Output string
	Unordered    bool
}

// funcs are the test functions of one test package, as go test finds them.
type funcs struct {
	Tests, Fuzz []string
	Examples    []example
	Main        string
}

type pkgTests struct {
	Path               string
	Dir                string
	HasExternal        bool
	Refs               []string
	Internal, External funcs
}

// isTest is the rule of go test: the prefix, then nothing or a character
// that is not a lower case letter.
func isTest(name, prefix string) bool {
	if len(name) < len(prefix) || name[:len(prefix)] != prefix {
		return false
	}
	if len(name) == len(prefix) {
		return true
	}
	r, _ := utf8.DecodeRuneInString(name[len(prefix):])
	return !unicode.IsLower(r)
}

func funcsOf(dir string, names []string) funcs {
	var f funcs
	fset := token.NewFileSet()
	var files []*ast.File
	for _, name := range names {
		file, err := parser.ParseFile(fset, filepath.Join(dir, name), nil, parser.ParseComments)
		if err != nil {
			fail("%v", err)
		}
		files = append(files, file)
		for _, d := range file.Decls {
			fn, ok := d.(*ast.FuncDecl)
			if !ok || fn.Recv != nil || fn.Type.TypeParams != nil {
				continue
			}
			switch n := fn.Name.Name; {
			case n == "TestMain" && isParam(fn, "M"):
				f.Main = n
			case isTest(n, "Test") && isParam(fn, "T"):
				f.Tests = append(f.Tests, n)
			case isTest(n, "Fuzz") && isParam(fn, "F"):
				f.Fuzz = append(f.Fuzz, n)
			}
		}
	}
	for _, e := range doc.Examples(files...) {
		if e.Output == "" && !e.EmptyOutput {
			continue
		}
		f.Examples = append(f.Examples, example{"Example" + e.Name, e.Output, e.Unordered})
	}
	sort.Slice(f.Examples, func(i, j int) bool { return f.Examples[i].Name < f.Examples[j].Name })
	return f
}

// isParam: the one parameter is a pointer to testing.<kind>, as go test
// asks of a test, a fuzz target and TestMain.
func isParam(fn *ast.FuncDecl, kind string) bool {
	params := fn.Type.Params.List
	if len(params) != 1 || len(params[0].Names) > 1 || fn.Type.Results != nil {
		return false
	}
	star, ok := params[0].Type.(*ast.StarExpr)
	if !ok {
		return false
	}
	sel, ok := star.X.(*ast.SelectorExpr)
	return ok && sel.Sel.Name == kind
}
