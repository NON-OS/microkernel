// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

// go_trap traps into the kernel by itself: ownTrap, in assembly beside this
// file, holds the machine trap outside the runtime and syscall entries of
// the port. test/run.sh expects tools/nonos-native-check to refuse it.
package main

import "os"

func ownTrap(number uintptr) uintptr

func main() {
	os.Exit(int(ownTrap(39)))
}
