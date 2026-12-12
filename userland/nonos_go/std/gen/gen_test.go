// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

package main

import (
	"os"
	"path/filepath"
	"slices"
	"testing"
)

func TestInternalNameKeepsTheConstraintOfTheName(t *testing.T) {
	for f, want := range map[string]string{
		"js_test.go":          "js_nonosstd.go",
		"reader_test.go":      "reader_nonosstd.go",
		"exec_linux_test.go":  "nonosstd_exec_linux.go",
		"a_b_amd64_test.go":   "nonosstd_a_b_amd64.go",
		"export_test.go":      "export_nonosstd.go",
		"sys_unix_go_test.go": "nonosstd_sys_unix_go.go",
	} {
		if got := internalName(f); got != want {
			t.Errorf("internalName(%q) = %q, want %q", f, got, want)
		}
	}
}

func TestLinkOfIsTheTreeThatMayImportIt(t *testing.T) {
	for path, want := range map[string]string{
		"bufio":                         "nonosstdlink",
		"internal/trace":                "nonosstdlink",
		"crypto/internal/fips140/aes":   "crypto/nonosstdlink",
		"internal/trace/internal/oldtr": "internal/trace/nonosstdlink",
		"log/slog/internal/buffer":      "log/slog/nonosstdlink",
	} {
		if got := linkOf(path); got != want {
			t.Errorf("linkOf(%q) = %q, want %q", path, got, want)
		}
	}
}

func TestIsTestIsTheRuleOfGoTest(t *testing.T) {
	for name, want := range map[string]bool{
		"Test": true, "TestX": true, "Test_x": true, "Testing": false, "Tes": false,
	} {
		if got := isTest(name, "Test"); got != want {
			t.Errorf("isTest(%q) = %v", name, got)
		}
	}
}

func TestRefsOfStayInsideTheTreeAndOutOfTestdata(t *testing.T) {
	src := t.TempDir()
	dir := filepath.Join(src, "a", "b")
	for _, d := range []string{"testdata", "../c/testdata", "../../top"} {
		if err := os.MkdirAll(filepath.Join(dir, d), 0o755); err != nil {
			t.Fatal(err)
		}
	}
	test := `x := "../c/testdata/*.txt"; y := "testdata/z"; z := "./testdata/q"
		w := "../.."; v := "../../top/f"; u := "../../../out"; s := ".."`
	if err := os.WriteFile(filepath.Join(dir, "b_test.go"), []byte(test), 0o644); err != nil {
		t.Fatal(err)
	}
	got := refsOf(dir, 2, []string{"b_test.go"})
	want := []string{"../../top", "../c/testdata"}
	if !slices.Equal(got, want) {
		t.Errorf("refsOf = %q, want %q", got, want)
	}
}
