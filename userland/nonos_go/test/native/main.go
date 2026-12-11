// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

// go_native reaches the parts of the port that call the kernel: standard
// output, a file, the clock, and a goroutine parked and woken. build.sh
// builds it for nonos/amd64 and nonos/arm64 and holds where it traps to
// test/traps-<arch>.txt, as test/run.sh does; a booted run prints "go-native 3/3".
package main

import (
	"fmt"
	"os"
	"sync"
	"time"
)

func main() {
	ok := 0
	var wg sync.WaitGroup
	wg.Add(1)
	go func() { defer wg.Done(); time.Sleep(time.Millisecond) }()
	wg.Wait()
	ok++
	if _, err := os.Stat("."); err == nil {
		ok++
	}
	if time.Now().Unix() > 0 {
		ok++
	}
	fmt.Printf("go-native %d/3\n", ok)
	if ok != 3 {
		os.Exit(1)
	}
}
