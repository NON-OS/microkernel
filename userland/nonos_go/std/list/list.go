// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

// Package gostdlist is the type the lists of go-std share: the build adds
// it to the tree as internal/gostdlist, which every package of the
// standard library may import.
package gostdlist

import "testing"

// Pkg is one package of a batch: what go test would put in its main.
type Pkg struct {
	Path     string
	Tests    []testing.InternalTest
	Fuzz     []testing.InternalFuzzTarget
	Examples []testing.InternalExample
	Main     func(*testing.M)
}
