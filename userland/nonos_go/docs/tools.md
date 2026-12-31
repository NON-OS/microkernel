# nonos_go: the Go tools as NONOS programs

This page covers the Go tools built to run on NONOS itself, and what `go build` asks of the system there.

## The Go tools as NONOS programs

```
userland/nonos_go/build-tools.sh NONOS_GO_OUT [DEST]   # default NONOS_GO_OUT/tools
```

builds `cmd/go`, `cmd/compile`, `cmd/asm` and `cmd/link` from the patched
tree, each a static PIE for `nonos/amd64` and for `nonos/arm64`, with
`-trimpath -ldflags='-s -w'`, and lays out per machine the GOROOT a store
carries: `bin/go.elf`, `pkg/tool/nonos_ARCH/{compile,asm,link}.elf`, and
`src`, `pkg/include`, `go.env` and `VERSION`. The script signs nothing: the
certificate, manifest and attestation trailer a started program has beside
its image are for a seal to write, and no seal carries the Go tools yet.

Each image is then checked by `tools/nonos_go_probe/check.py`. A Go program
links no C library: the runtime and `syscall` trap into the kernel
themselves, by SYSCALL on amd64 and SVC on arm64, in two assembly files per
machine (`runtime/sys_nonos_ARCH.s`, `syscall/asm_nonos_ARCH.s`). The check
fails an image that is not a static PIE for its machine, or that holds a
relocation that is not relative or a relocation table the kernel loader
does not apply. It reads every assembly file of the build as source and
fails the build when another file holds a trap, by its name (`SYSCALL`,
`SYSENTER`, `INT $0x80`, `SVC`) or spelled as `BYTE`, `WORD` or `LONG`
data in the code; the Go compiler emits none of its own. On arm64, where an
instruction is one aligned word, it also counts the SVC words of each
image and fails an image with none or with more than the port wrote. It
does not read the instructions of an amd64 image.

| Image | nonos/amd64, bytes | nonos/arm64, bytes |
|---|---|---|
| `go.elf` | 13 197 604 | 12 124 452 |
| `compile.elf` | 26 550 564 | 24 903 972 |
| `asm.elf` | 5 759 268 | 5 570 852 |
| `link.elf` | 6 246 692 | 5 898 532 |

Patch 0023 takes the back ends of the other machines out of the compiler
and the linker: before it `compile.elf` was 29 815 076 and 27 984 164
bytes, `link.elf` 7 549 220 and 7 012 644. What is left of the amd64
compiler is mostly its own code and the tables the Go runtime reads: 11.9
MB of text, 7.7 MB of function tables and 2.8 MB of relative relocations,
24 bytes each, where before the patch they were 13.8, 8.8 and 3.0 MB. With the standard library sources the
layout is 98 MiB for amd64 and 95 MiB for arm64. On arm64 each image holds 7 SVC words, the 7 the two
files of the port hold.

`MkProcSpawn` takes no image over 16 MiB
([`bounds.rs:27`](../../../src/syscall/microkernel/capsule_load/bounds.rs#L27 "ELF_MAX")).
`compile.elf` is over it on both machines, by 9.3 MiB on amd64 with two
back ends left and no symbol table and no DWARF left to drop. `go.elf` is
under it: `build-tools.sh` builds the go tool with `cmd_go_bootstrap`,
without module download over HTTP, the checksum database and telemetry,
which the go-test runner turns off. No kernel at this commit starts the
Go compiler, so `go build` has not run on a booted NONOS;
[the proposal](../../../docs/proposals/go-build-on-a-booted-image.md) lists
what a booted run needs.

## What go build asks of the system

Read from the calls the tools made under the probe (see Test) and from the
code that serves each.

| `go build` needs | What serves it | State |
|---|---|---|
| to start `compile`, `asm` and `link` as children | `MkProcSpawn` of a signed program: the image and three signed files in the store (patch 0006) | the tools are found as `<name>.elf` (patch 0020); `compile.elf` is over the spawn bound, and no seal signs the tools |
| arguments of any length | one start block of 4096 bytes for the working directory, environment and arguments ([`bounds.rs:36`](../../../src/syscall/microkernel/capsule_load/bounds.rs#L36 "ARGS_MAX")) | the go tool passes over 1024 bytes of arguments in a response file (patch 0020) |
| the output of a tool, whole | `MkProcOutput`, drained by a goroutine (patch 0006) | the port starts a child on the default route, where a write to a full inbox is dropped ([`mod.rs:29`](../../../src/process/stdio_route/mod.rs#L29 "Own")); a long compiler error can lose lines |
| to wait for a tool and read its exit code | `MkWait` (patch 0006) | served |
| up to `-p N` tools at once | 64 live children and 16 generations ([`child_bounds.rs:23`](../../../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/child_bounds.rs#L23 "MAX_LIVE_CHILDREN")); the spawns in flight together hold at most two calls at their bound, and one past that is refused ENOMEM ([`src/syscall/microkernel/capsule_load/hold.rs:39`](../../../src/syscall/microkernel/capsule_load/hold.rs#L39 "hold")) | two spawns at their bound are admitted together ([`bounds.rs:78`](../../../src/syscall/microkernel/capsule_load/bounds.rs#L78 "IN_FLIGHT_MAX")), so `-p 2` is refused only when a spawn of another capsule is in flight in the same moment or the kernel heap is at its floor, and `-p 3` or more by the build itself; the port does not start a tool again after ENOMEM. Read from the code, not seen in a run, since the probe starts a child in one step |
| GOROOT, GOCACHE and GOTMPDIR as files | the file service, `vfs_pool` | served; a path is at most the 255 bytes its length byte says, under the bound of the service ([`types.rs:103`](../../capsule_vfs/src/protocol/types.rs#L103 "MAX_PATH_BYTES")), and a listing over 64 KiB leaves names out ([`types.rs:110`](../../capsule_vfs/src/protocol/types.rs#L110 "MAX_LIST_BYTES")) |
| room in the store for the cache and the work files | 8192 names in all and 2048 made by one process on the smallest machine, and a name more for each 32 KiB of a larger budget, at most 32768 and a quarter of them by one process ([`budget_size.rs:65-67`](../../capsule_vfs/src/store/fdtable/budget_size.rs#L65-L67 "names_for")), 1024 open handles and 512 of one process ([`types.rs:22`](../../capsule_vfs/src/store/fdtable/types.rs#L22 "MAX_FILES")), 160 MiB in the files clients made, or a quarter of the memory of the machine where that is more ([`budget.rs:40`](../../capsule_vfs/src/store/fdtable/budget.rs#L40 "DATA_BYTES_MAX")); past one the service answers ENOSPC | the probe keeps these counts and refuses the same way; what the test build reached is under Figures. The go tool makes every cache entry itself, so its names count against one process |
| file locks between go processes | whole-file locks of the file service ([`lock.rs:25`](../../capsule_vfs/src/server/handlers/lock.rs#L25 "lock")) | `syscall.Flock` (patch 0021) |
| to rename a file onto an existing one | the replace byte of a rename ([`rename.rs:72`](../../capsule_vfs/src/server/handlers/rename.rs#L72 "replace")) | sent (patch 0022) |
| file times, to mark a cache entry used | set-times of the file service, in milliseconds ([`settimes.rs:33`](../../capsule_vfs/src/server/handlers/settimes.rs#L33 "settimes")) | `syscall.UtimesNano` (patch 0022) |
| cache files mapped into memory | no shared file mapping on NONOS | the go tool reads the file (patch 0020) |
| signals, to clean up on an interrupt | none delivered | the go tool names no signal (patch 0020) |
| its environment | the `env=` entries of the start block (patch 0006) | served; GOROOT must be set, since a `-trimpath` image names no tree, and GOCACHE or HOME, since nothing else names a cache directory |
| another toolchain, by exec | no exec on NONOS | refused as on js and wasip1 (patch 0020); run with `GOTOOLCHAIN=local` |
| telemetry counters and their uploader | mapped files and a child at every run | off on nonos (patch 0020) |
| modules from a network | `net.sockets` and `net.dns` | not run: the check builds with `GOPROXY=off` |
| to run what it built (`go run`, `go test`) | `MkProcSpawn` in its local form, as the Terminal starts a local build ([`userland/capsule_terminal/src/command/builtin/dev/start.rs:92`](../../capsule_terminal/src/command/builtin/dev/start.rs#L92 "proc_spawn")) | not in the port: `StartProcess` starts signed programs alone, and a program `go build` wrote has no signature |

The tools call no function of the NONOS C library, so none is missing for
them and `userland/nonos_musl` is not changed.
