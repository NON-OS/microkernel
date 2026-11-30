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
	"bytes"
	"errors"
	"fmt"
	"io"
	"io/fs"
	"os"
	"path/filepath"
	"runtime"
	"slices"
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

func files() (bool, string) {
	dir := filepath.Join(os.TempDir(), fmt.Sprintf("go-proof-%d", os.Getpid()))
	if err := os.MkdirAll(dir, 0o755); err != nil {
		return false, "mkdir: " + err.Error()
	}
	defer os.RemoveAll(dir)
	name := filepath.Join(dir, "data.bin")
	want := bytes.Repeat([]byte("NONOS-go "), 20000) // 180000 bytes: several reads and writes
	if err := os.WriteFile(name, want, 0o644); err != nil {
		return false, "write: " + err.Error()
	}
	got, err := os.ReadFile(name)
	if err != nil {
		return false, "read: " + err.Error()
	}
	if !bytes.Equal(got, want) {
		return false, fmt.Sprintf("read back %d bytes, wrote %d", len(got), len(want))
	}
	fi, err := os.Stat(name)
	if err != nil || fi.Size() != int64(len(want)) || fi.IsDir() {
		return false, fmt.Sprintf("stat: %v %v", fi, err)
	}
	f, err := os.OpenFile(name, os.O_RDWR, 0)
	if err != nil {
		return false, "open: " + err.Error()
	}
	if _, err := f.Seek(9, io.SeekStart); err != nil {
		return false, "seek: " + err.Error()
	}
	buf := make([]byte, 5)
	if _, err := io.ReadFull(f, buf); err != nil || string(buf) != "NONOS" {
		return false, fmt.Sprintf("read at 9: %q %v", buf, err)
	}
	f.Close()
	if _, err := os.OpenFile(name, os.O_CREATE|os.O_EXCL|os.O_WRONLY, 0o644); !errors.Is(err, fs.ErrExist) {
		return false, fmt.Sprintf("O_EXCL on an existing file: %v", err)
	}
	moved := filepath.Join(dir, "moved.bin")
	if err := os.Rename(name, moved); err != nil {
		return false, "rename: " + err.Error()
	}
	if _, err := os.Stat(name); !errors.Is(err, fs.ErrNotExist) {
		return false, fmt.Sprintf("old name after rename: %v", err)
	}
	if err := os.Truncate(moved, 100); err != nil {
		return false, "truncate: " + err.Error()
	}
	if fi, err := os.Stat(moved); err != nil || fi.Size() != 100 {
		return false, fmt.Sprintf("size after truncate: %v %v", fi, err)
	}
	return true, fmt.Sprintf("%d bytes round-tripped through vfs_pool", len(want))
}

func dirs() (bool, string) {
	dir := filepath.Join(os.TempDir(), fmt.Sprintf("go-proof-dir-%d", os.Getpid()))
	if err := os.MkdirAll(filepath.Join(dir, "sub"), 0o755); err != nil {
		return false, "mkdir: " + err.Error()
	}
	defer os.RemoveAll(dir)
	for _, n := range []string{"a.txt", "b.txt"} {
		if err := os.WriteFile(filepath.Join(dir, n), []byte(n), 0o644); err != nil {
			return false, "write: " + err.Error()
		}
	}
	ents, err := os.ReadDir(dir)
	if err != nil {
		return false, "readdir: " + err.Error()
	}
	var names []string
	for _, e := range ents {
		n := e.Name()
		if e.IsDir() {
			n += "/"
		}
		names = append(names, n)
	}
	slices.Sort(names)
	if !slices.Equal(names, []string{"a.txt", "b.txt", "sub/"}) {
		return false, fmt.Sprintf("entries %q", names)
	}
	if err := os.Chdir(dir); err != nil {
		return false, "chdir: " + err.Error()
	}
	b, err := os.ReadFile("a.txt")
	os.Chdir("/")
	if err != nil || string(b) != "a.txt" {
		return false, fmt.Sprintf("relative read after chdir: %q %v", b, err)
	}
	if err := os.RemoveAll(dir); err != nil {
		var left []string
		filepath.WalkDir(dir, func(p string, d fs.DirEntry, err error) error {
			if err != nil {
				left = append(left, p+" ("+err.Error()+")")
				return nil
			}
			left = append(left, p)
			return nil
		})
		return false, fmt.Sprintf("removeall: %v; left %q", err, left)
	}
	if _, err := os.Stat(dir); !errors.Is(err, fs.ErrNotExist) {
		return false, fmt.Sprintf("after removeall: %v", err)
	}
	return true, fmt.Sprintf("entries %q, chdir and RemoveAll", names)
}
