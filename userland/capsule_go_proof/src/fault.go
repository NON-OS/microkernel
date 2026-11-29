// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.
//
// You should have received a copy of the GNU Affero General Public License
// along with this program. If not, see <https://www.gnu.org/licenses/>.

package main

import (
	"errors"
	"fmt"
	"os/exec"
	"runtime"
	"sync"
	"time"
	"unsafe"
)

// faultArg starts the program as the fault check's child; faultBothArg as
// the child in which two threads fault at once.
const (
	faultArg     = "fault-child"
	faultBothArg = "fault-child-both"
)

// faultAddr is where the faulting threads write: inside the null page,
// which the kernel never backs on a fault. Other unmapped user addresses are
// filled with a zero page on first touch, so a write there would succeed.
// It is not nil, so the compiler's explicit nil check lets it through to a
// real fault.
const faultAddr = 0x8

// faultStatus is the status a process ended by a fault reports:
// 128 + SIGSEGV, as the kernel gives it.
const faultStatus = 128 + 11

// faultWait bounds how long the check waits for the child: one whose
// process outlives its faulting thread never ends by itself.
const faultWait = 30 * time.Second

// faultChild is the child's side: the main goroutine keeps the leader
// thread, `threads` other threads write into the null page, and the
// leader waits on a channel no one sends to. Only the end of the whole
// process ends it.
func faultChild(threads int) {
	runtime.LockOSThread()
	var ready, start sync.WaitGroup
	ready.Add(threads)
	start.Add(1)
	for i := 0; i < threads; i++ {
		go func() {
			runtime.LockOSThread()
			ready.Done()
			start.Wait()
			p := (*uint64)(unsafe.Pointer(uintptr(faultAddr)))
			*p = 1
		}()
	}
	// Every faulting thread is running before any faults, so with more
	// than one they fault together.
	ready.Wait()
	start.Done()
	<-make(chan struct{})
}

// faultCheck starts the child given arg and checks that a fault in its
// threads ends its whole process, with the fault's status, and in bounded
// time.
func faultCheck(arg string) (bool, string) {
	cmd := exec.Command(self, arg)
	if err := cmd.Start(); err != nil {
		return false, "start: " + err.Error()
	}
	done := make(chan error, 1)
	go func() { done <- cmd.Wait() }()
	start := time.Now()
	select {
	case err := <-done:
		var ee *exec.ExitError
		if !errors.As(err, &ee) || ee.ExitCode() != faultStatus {
			return false, fmt.Sprintf("child ended with %v, want exit status %d", err, faultStatus)
		}
		return true, fmt.Sprintf("%s: the fault ended the child's whole process, status %d, in %v",
			arg, ee.ExitCode(), time.Since(start).Round(time.Millisecond))
	case <-time.After(faultWait):
		cmd.Process.Kill()
		<-done
		return false, fmt.Sprintf("child still running %v after its thread faulted: the rest of the process outlived the fault", faultWait)
	}
}
