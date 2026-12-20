# Go

This page is for a developer who writes Go for NONOS. The port is Go 1.27.4 with patches that add `GOOS=nonos` for `amd64` and `arm64` (`userland/nonos_go`). The result is an ordinary Go installation on the build machine that also targets NONOS. Status: built. [Row O-R4](../../release/0.9.4/os-apps.md#runtimes-and-compilers) records a partial booted run of `go test std`, 3 of 22 batches, with failures; it is not a pass.

## Build the toolchain

```
userland/nonos_go/build.sh target/nonos_go
```

It needs a Go of 1.24.6 or later on the build machine, fetches the release source and checks its sha256, applies `patches/` to a fresh tree, runs `make.bash`, and builds every standard library package for both machines; a package that does not compile fails the build ([`userland/nonos_go/build.sh:12`](../../../userland/nonos_go/build.sh#L12 "out-dir")). One toolchain serves both machines, so there is one out directory.

## Hello world

```go
package main

import "fmt"

func main() {
	fmt.Println("hello from NONOS")
}
```

With a `go.mod` beside it:

```
GOOS=nonos GOARCH=amd64 target/nonos_go/go/bin/go build -o hello .
```

The command is the one `build.sh` documents ([`userland/nonos_go/build.sh:7`](../../../userland/nonos_go/build.sh#L7 "GOOS=nonos")) and runs itself for its native check program ([`userland/nonos_go/build.sh:92`](../../../userland/nonos_go/build.sh#L92 "test/native")); `GOARCH=arm64` gives the aarch64 program. The result is a static PIE. That check program, `userland/nonos_go/test/native/main.go`, is a fuller example: a goroutine, a file stat and the clock.

## How a call reaches NONOS

Go does not use the C library. The runtime and the `syscall` package call the kernel themselves, in seven assembly entries on amd64 and six on arm64, and no other Go code traps ([`userland/nonos_go/test/traps-x86_64.txt:1-7`](../../../userland/nonos_go/test/traps-x86_64.txt#L1-L7 "runtime.nonosSyscall6.abi0")). `build.sh` refuses a program with a trap outside them. Files, time and randomness go to the NONOS services (patch 0003), sockets and names to `net.sockets` and `net.dns` (patches 0004 and 0005), and child processes start with MkProcSpawn (patch 0006). The answers match those of the C library where both serve a call: [the system call layer](system-calls.md).

## Not served

| What | Why | Code |
|---|---|---|
| signals: `os/signal`, a CPU profile of `runtime/pprof`, asynchronous preemption | NONOS delivers no signal to a native program, so the runtime installs no handler | [`userland/nonos_go/patches/0002-runtime-nonos-amd64.patch:347`](../../../userland/nonos_go/patches/0002-runtime-nonos-amd64.patch#L347 "preemptMSupported") |
| cgo | the port builds with `CGO_ENABLED=0` | [`userland/nonos_go/test/run.sh:34`](../../../userland/nonos_go/test/run.sh#L34 "CGO_ENABLED=0") |
| `go build` on a booted NONOS | `compile.elf` is over the 16 MiB a program image may be | [`src/syscall/microkernel/capsule_load/bounds.rs:27`](../../../src/syscall/microkernel/capsule_load/bounds.rs#L27 "ELF_MAX") |
| `go run`, `go test` starting what they built | the port has no local form of MkProcSpawn, so a program the machine built itself has no signature to start with | [`userland/nonos_go/docs/tests.md:51`](../../../userland/nonos_go/docs/tests.md#L51 "go run") |
| `plugin`, `-buildmode=shared` | NONOS has no dynamic loader, and the native check refuses a program that names one | [`tools/nonos-native-check:86`](../../../tools/nonos-native-check#L86 "names a dynamic loader") |

## Into an image

The Go programs in images today are development tools: `go-std`, the standard library tests in batches ([`userland/capsule_go_std/Capsule.mk:16-17`](../../../userland/capsule_go_std/Capsule.mk#L16-L17 "go-std")), `go-tests` and `go-proof`. A Go program becomes a capsule as in [Putting a program into an image](capsules.md), with the program `go build` wrote as `CAPSULE_PREBUILT_BIN`. A program that uses the network asks for Network and names `net.sockets` and `net.dns` among its peers, as `go-proof` does ([`userland/capsule_go_proof/Capsule.mk:42`](../../../userland/capsule_go_proof/Capsule.mk#L42 "net.sockets")).

## Checks

`userland/nonos_go/test/run.sh` holds the native check program and the proof program to the trap list of each machine, and shows that `test/trap`, which traps in assembly of its own, is refused. Nothing is run, so it is the same check for both machines.
