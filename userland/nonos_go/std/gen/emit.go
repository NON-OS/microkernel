// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

package main

import (
	"bytes"
	"fmt"
	"go/format"
	"strconv"
)

// used: whether the generated list names anything of the package.
func (f funcs) used() bool {
	return len(f.Tests)+len(f.Fuzz)+len(f.Examples) > 0 || f.Main != ""
}

func formatted(b *bytes.Buffer) []byte {
	out, err := format.Source(b.Bytes())
	if err != nil {
		fail("the generated list does not parse: %v", err)
	}
	return out
}

// emitLink writes the list of the packages of one link package: each with
// its tests, fuzz targets and examples in the order go test runs them,
// the internal test package before the external one.
func emitLink(pkgs []pkgTests) []byte {
	var b bytes.Buffer
	b.WriteString("// Written by userland/nonos_go/std/gen for go-std; not to be edited.\n\npackage nonosstdlink\n\n")
	b.WriteString("import (\n\t\"internal/gostdlist\"\n\t\"testing\"\n")
	for i, p := range pkgs {
		if p.Internal.used() {
			fmt.Fprintf(&b, "\tp%d %q\n", i, p.Path)
		} else {
			fmt.Fprintf(&b, "\t_ %q\n", p.Path)
		}
		if p.External.used() {
			fmt.Fprintf(&b, "\tx%d %q\n", i, p.Path+"/nonosx")
		} else if p.HasExternal {
			fmt.Fprintf(&b, "\t_ %q\n", p.Path+"/nonosx")
		}
	}
	b.WriteString(")\n\nvar _ testing.InternalTest\n\nvar Packages = []gostdlist.Pkg{\n")
	for i, p := range pkgs {
		fmt.Fprintf(&b, "\t{Path: %q,\n", p.Path)
		sides := []struct {
			alias string
			f     funcs
		}{{fmt.Sprintf("p%d", i), p.Internal}, {fmt.Sprintf("x%d", i), p.External}}
		b.WriteString("\t\tTests: []testing.InternalTest{\n")
		for _, s := range sides {
			for _, t := range s.f.Tests {
				fmt.Fprintf(&b, "\t\t\t{Name: %q, F: %s.%s},\n", t, s.alias, t)
			}
		}
		b.WriteString("\t\t},\n\t\tFuzz: []testing.InternalFuzzTarget{\n")
		for _, s := range sides {
			for _, t := range s.f.Fuzz {
				fmt.Fprintf(&b, "\t\t\t{Name: %q, Fn: %s.%s},\n", t, s.alias, t)
			}
		}
		b.WriteString("\t\t},\n\t\tExamples: []testing.InternalExample{\n")
		for _, s := range sides {
			for _, e := range s.f.Examples {
				fmt.Fprintf(&b, "\t\t\t{Name: %q, F: %s.%s, Output: %s, Unordered: %v},\n",
					e.Name, s.alias, e.Name, strconv.Quote(e.Output), e.Unordered)
			}
		}
		b.WriteString("\t\t},\n")
		for _, s := range sides {
			if s.f.Main != "" {
				fmt.Fprintf(&b, "\t\tMain: %s.TestMain,\n", s.alias)
			}
		}
		b.WriteString("\t},\n")
	}
	b.WriteString("}\n")
	return formatted(&b)
}

// emitMain writes the list of the program: the packages of every link
// package, in import path order, and the packages left out.
func emitMain(links []string, skips [][2]string) []byte {
	var b bytes.Buffer
	b.WriteString("// Written by userland/nonos_go/std/gen for go-std; not to be edited.\n\npackage main\n\nimport (\n")
	b.WriteString("\t\"cmp\"\n\t\"internal/gostdlist\"\n\t\"slices\"\n")
	for i, l := range links {
		fmt.Fprintf(&b, "\tl%d %q\n", i, l)
	}
	b.WriteString(")\n\nvar packages = slices.SortedFunc(slices.Values(slices.Concat(\n")
	for i := range links {
		fmt.Fprintf(&b, "\tl%d.Packages,\n", i)
	}
	b.WriteString(")), func(a, b gostdlist.Pkg) int { return cmp.Compare(a.Path, b.Path) })\n\nvar skips = []skip{\n")
	for _, s := range skips {
		fmt.Fprintf(&b, "\t{%q, %q},\n", s[0], s[1])
	}
	b.WriteString("}\n")
	return formatted(&b)
}
