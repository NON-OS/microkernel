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

// go_proof is the Go port's bring-up proof: a native GOOS=nonos program
// that prints one PASS or FAIL line per runtime subsystem on its stdout.
// It proves the runtime's own layer (threads, futexes, memory, clocks,
// nil checks) and the syscall layer over NONOS services: standard
// output, arguments, the environment, time, files on vfs_pool, and
// sockets and names on net.sockets and net.dns, and child processes
// started with os/exec.
package main

import (
	"fmt"
	"os"
	"runtime"
	"sync"
	"sync/atomic"
	"time"
)

var failed int

func report(name string, ok bool, detail string) {
	if ok {
		println("GO-PROOF PASS", name, detail)
		return
	}
	failed++
	println("GO-PROOF FAIL", name, detail)
}

type node struct {
	next *node
	val  int
}

//go:noinline
func deref(n *node) int { return n.val }

func nilCheck() (ok bool) {
	defer func() {
		r := recover()
		err, isErr := r.(runtime.Error)
		ok = isErr && err.Error() == "runtime error: invalid memory address or nil pointer dereference"
	}()
	var n *node
	deref(n)
	return false
}

func channels() (int, bool) {
	const workers = 1000
	ch := make(chan int)
	for i := 0; i < workers; i++ {
		go func(i int) { ch <- i }(i)
	}
	sum := 0
	for i := 0; i < workers; i++ {
		sum += <-ch
	}
	return sum, sum == workers*(workers-1)/2
}

// threads runs goroutines locked to their own OS threads, so the
// runtime must start new NONOS threads, and has them contend on one
// mutex, which parks through the kernel futex.
func threads() (int64, bool) {
	const n = 4
	const per = 20000
	var mu sync.Mutex
	var count int64
	var wg sync.WaitGroup
	for i := 0; i < n; i++ {
		wg.Add(1)
		go func() {
			defer wg.Done()
			runtime.LockOSThread()
			defer runtime.UnlockOSThread()
			for j := 0; j < per; j++ {
				mu.Lock()
				count++
				mu.Unlock()
				if j%1000 == 0 {
					runtime.Gosched()
				}
			}
		}()
	}
	wg.Wait()
	return count, count == n*per
}

var sink [][]byte

func memory() (uint32, bool) {
	var before, after runtime.MemStats
	runtime.ReadMemStats(&before)
	for i := 0; i < 256; i++ {
		b := make([]byte, 1<<20)
		b[0], b[len(b)-1] = byte(i), byte(i)
		sink = append(sink, b)
		if len(sink) > 16 {
			sink = sink[1:]
		}
	}
	runtime.GC()
	runtime.ReadMemStats(&after)
	return after.NumGC - before.NumGC, after.NumGC > before.NumGC
}

func main() {
	if len(os.Args) > 1 && os.Args[1] == childArg {
		execChild()
	}
	if len(os.Args) > 1 && os.Args[1] == faultArg {
		faultChild(1)
	}
	if len(os.Args) > 1 && os.Args[1] == faultBothArg {
		faultChild(2)
	}
	println("GO-PROOF start: go", runtime.Version(), runtime.GOOS+"/"+runtime.GOARCH, "cpus", runtime.NumCPU())

	report("nil-check", nilCheck(), "nil dereference recovered as a runtime error")

	sum, ok := channels()
	report("goroutines", ok, "sum")
	println("  sum =", sum)

	count, ok := threads()
	report("threads-futex", ok, "locked threads contending one mutex")
	println("  count =", count)

	gcs, ok := memory()
	report("memory-gc", ok, "256 MiB allocated through the collector")
	println("  collections =", gcs)

	var ticks atomic.Int64
	done := make(chan bool)
	go func() {
		for i := 0; i < 100; i++ {
			ticks.Add(1)
			runtime.Gosched()
		}
		done <- true
	}()
	<-done
	report("scheduler", ticks.Load() == 100, "Gosched round trips")

	ok, detail := clocks()
	report("time", ok, detail)

	ok, detail = files()
	report("files", ok, detail)

	ok, detail = dirs()
	report("dirs", ok, detail)
	ok, detail = locks()
	report("file-locks", ok, detail)
	ok, detail = replaces()
	report("rename-replaces", ok, detail)
	ok, detail = fileTimes()
	report("file-times", ok, detail)

	ok, detail = netNames()
	report("net-names", ok, detail)
	ok, detail = netTCP()
	report("net-tcp", ok, detail)
	ok, detail = netDeadline()
	report("net-deadline", ok, detail)
	ok, detail = netRefused()
	report("net-refused", ok, detail)
	ok, detail = netUDP()
	report("net-udp", ok, detail)
	ok, detail = netUDPUnconnected()
	report("net-udp-unconnected", ok, detail)
	ok, detail = netListen()
	report("net-listen", ok, detail)

	ok, detail = execCheck()
	report("exec", ok, detail)

	ok, detail = faultCheck(faultArg)
	report("fault-ends-process", ok, detail)
	ok, detail = faultCheck(faultBothArg)
	report("fault-two-threads", ok, detail)

	report("args-env", len(os.Args) >= 1 && os.Args[0] == "go_proof" && os.Getenv("GO_PROOF_UNSET") == "",
		fmt.Sprintf("args=%q pid=%d ppid=%d", os.Args, os.Getpid(), os.Getppid()))
	wd, err := os.Getwd()
	report("getwd", err == nil && wd == "/", fmt.Sprintf("wd=%q err=%v", wd, err))

	if failed == 0 {
		println("GO-PROOF DONE all passed")
	} else {
		println("GO-PROOF DONE failures:", failed)
	}
}

func clocks() (bool, string) {
	t0 := time.Now()
	m0 := time.Now()
	time.Sleep(50 * time.Millisecond)
	slept := time.Since(m0)
	timer := time.NewTimer(20 * time.Millisecond)
	select {
	case <-timer.C:
	case <-time.After(5 * time.Second):
		return false, "timer never fired"
	}
	year := t0.Year()
	ok := slept >= 50*time.Millisecond && slept < 2*time.Second && year >= 2025
	return ok, fmt.Sprintf("sleep 50ms took %v, wall %s", slept.Round(time.Millisecond), t0.UTC().Format(time.RFC3339))
}
