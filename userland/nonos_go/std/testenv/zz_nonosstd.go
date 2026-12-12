// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

package testenv

import "errors"

// go-std is one program that runs the tests of many packages: a test that
// starts its own binary again or the go tool would start the whole batch
// or a tool go-std does not carry. The build of go-std adds this file to
// internal/testenv, on NONOS and in the Linux reference alike, so such a
// test skips on both, by the reason below.
func init() {
	errNoSpawn := errors.New("go-std is one program and starts no process")
	tryExec = func() error { return errNoSpawn }
	tryGoBuild = func() error { return errNoSpawn }
}
