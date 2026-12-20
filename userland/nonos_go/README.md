# nonos_go

The Go port: Go 1.27.4 with patches that add `GOOS=nonos` for
`amd64` and `arm64`. The result is an ordinary Go installation for the build
machine that also targets NONOS:

```
GOOS=nonos GOARCH=amd64 $OUT/go/bin/go build -o prog .
```

gives a static PIE that runs as a NONOS capsule. The runtime and the
`syscall` package call the kernel through the Mk syscalls (nonos-sys-v1);
files, time and randomness go to the NONOS services, sockets and names to
`net.sockets` and `net.dns`, and child processes start with `MkProcSpawn`.

## The patches

In `patches/`, applied in order to the source of the release tarball:

| Patch | What it adds |
|---|---|
| 0001, 0012 | the `nonos/amd64` and `nonos/arm64` targets in `cmd` and the runtime |
| 0002 | the runtime for `nonos/amd64` |
| 0003 | `syscall` and `os`: files, time and randomness over NONOS services |
| 0004, 0005 | `net`: sockets and names over `net.sockets` and `net.dns`; an unconnected UDP socket has no destination |
| 0006 | `syscall` and `os`: processes and pipes |
| 0018 | `runtime`: `exit` ends the whole process with MkExitGroup, from any thread |
| 0007 | building the tests of the standard library for NONOS |
| 0008, 0010, 0013, 0014 | nil checks: on closure pointers, and on the pointer of each `sync/atomic` operation, inline and in its assembly body; a nil check `sigpanic` returns to its own frame |
| 0015, 0016 | `runtime` and `runtime/debug`: `WriteHeapDump` gathers the dump in memory, at most 16 GiB, and writes it to the file after the world restarts; a dump without memory is reported on standard error and not written |
| 0009, 0011, 0017 | tests: the fault-catching runtime tests and links skipped, which NONOS does not have; the os tests list the package directory, not /etc, and go/types TestGenerate needs the source tree |
| 0020 | `cmd`: the go tool, compiler, assembler and linker build for nonos; a tool is `<name>.elf`, long arguments go in a response file, telemetry is off |
| 0021 | `syscall.Flock` over the file service, and `cmd/go` file locks built on it |
| 0022 | `syscall`: a rename replaces an existing file, `UtimesNano` sets file times and refuses a time the store cannot keep, a stat carries the access time, and `os.Root.Chtimes` makes the same call |
| 0023 | `cmd/compile`, `cmd/link`: built for nonos, each carries the amd64 and arm64 back ends alone; any other `GOARCH` is an unknown architecture |

## Build

```
userland/nonos_go/build.sh [out-dir [arch...]]   # default target/nonos_go, x86_64 and aarch64
```

It needs a Go of 1.24.6 or later on the build machine (`GOROOT_BOOTSTRAP`,
or `go` on the PATH), fetches `go1.27.4.src.tar.gz` from go.dev and checks
its sha256 (or takes `GO_SRC_TARBALL`), applies the patches to a fresh tree,
runs `make.bash`, and then builds every standard library package with code
for both `nonos/amd64` and `nonos/arm64`; a package that does not compile
fails the build. One toolchain serves both machines, so there is one
out-dir; `arch` (`x86_64`, `aarch64`) narrows the standard library build
and the check below to one of them.

## Native, checked

The port carries its own system-call layer: assembly entries of the
runtime and of `syscall` hold every trap, seven on amd64
(`test/traps-x86_64.txt`) and six on arm64 (`test/traps-aarch64.txt`, which
has no `settls`), and no other Go code traps. For each machine `build.sh`
builds `test/native` and holds it to `tools/nonos-native-check program
--traps` with the list of that machine: a static PIE for the machine, no
loader, only `R_X86_64_RELATIVE` or `R_AARCH64_RELATIVE` relocations, and
every trap (`SYSCALL`, `SYSENTER` or `INT` on amd64, `SVC` on arm64, read
with `llvm-objdump`) in one of those entries. The entries are held by
name: every Go program links each of them from the runtime, so a program
cannot bring a function of its own under one of the names.
`userland/capsule_go_proof/build.sh` holds the proof program to the same check before it writes
it, for the make build and the Nix build alike, and adds the pin table of its traps (adr/0008).
`test/run.sh [out [arch]]` checks the same for `test/native` and for the proof program, that the
proof program carries its pin table, that every entry the list names is in the program, and that
`test/trap`, which traps in assembly of its own, is refused. Nothing is
run, so it is the same check for both machines; the build machine runs no
arm64 program.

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
| `go.elf` | 17 428 772 | 15 991 076 |
| `compile.elf` | 26 534 180 | 24 903 972 |
| `asm.elf` | 5 759 268 | 5 570 852 |
| `link.elf` | 6 234 404 | 5 898 532 |

Patch 0023 takes the back ends of the other machines out of the compiler
and the linker: before it `compile.elf` was 29 815 076 and 27 984 164
bytes, `link.elf` 7 549 220 and 7 012 644. What is left of the amd64
compiler is mostly its own code and the tables the Go runtime reads: 11.9
MB of text, 7.7 MB of function tables and 2.8 MB of relative relocations,
24 bytes each, where before the patch they were 13.8, 8.8 and 3.0 MB. With the standard library sources the
layout is 102 MiB for amd64 and 98 MiB for arm64. On arm64 each image holds 7 SVC words, the 7 the two
files of the port hold.

`MkProcSpawn` takes no image over 16 MiB
([`bounds.rs:27`](../../src/syscall/microkernel/capsule_load/bounds.rs#L27 "ELF_MAX")).
`compile.elf` is over it on both machines, by 9.3 MiB on amd64 with two
back ends left, and `go.elf` on amd64, with no symbol table and no DWARF
left to drop. No kernel at this commit starts the
Go compiler, so `go build` has not run on a booted NONOS;
[the proposal](../../docs/proposals/go-build-on-a-booted-image.md) lists
what a booted run needs.

## What go build asks of the system

Read from the calls the tools made under the probe (see Test) and from the
code that serves each.

| `go build` needs | What serves it | State |
|---|---|---|
| to start `compile`, `asm` and `link` as children | `MkProcSpawn` of a signed program: the image and three signed files in the store (patch 0006) | the tools are found as `<name>.elf` (patch 0020); `compile.elf` is over the spawn bound, and no seal signs the tools |
| arguments of any length | one start block of 4096 bytes for the working directory, environment and arguments ([`bounds.rs:36`](../../src/syscall/microkernel/capsule_load/bounds.rs#L36 "ARGS_MAX")) | the go tool passes over 1024 bytes of arguments in a response file (patch 0020) |
| the output of a tool, whole | `MkProcOutput`, drained by a goroutine (patch 0006) | the port starts a child on the default route, where a write to a full inbox is dropped ([`mod.rs:29`](../../src/process/stdio_route/mod.rs#L29 "Own")); a long compiler error can lose lines |
| to wait for a tool and read its exit code | `MkWait` (patch 0006) | served |
| up to `-p N` tools at once | 64 live children and 16 generations ([`child_bounds.rs:23`](../../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/child_bounds.rs#L23 "MAX_LIVE_CHILDREN")); the spawns in flight together hold at most two calls at their bound, and one past that is refused ENOMEM ([`src/syscall/microkernel/capsule_load/hold.rs:39`](../../src/syscall/microkernel/capsule_load/hold.rs#L39 "hold")) | two spawns at their bound are admitted together ([`bounds.rs:78`](../../src/syscall/microkernel/capsule_load/bounds.rs#L78 "IN_FLIGHT_MAX")), so `-p 2` is refused only when a spawn of another capsule is in flight in the same moment or the kernel heap is at its floor, and `-p 3` or more by the build itself; the port does not start a tool again after ENOMEM. Read from the code, not seen in a run, since the probe starts a child in one step |
| GOROOT, GOCACHE and GOTMPDIR as files | the file service, `vfs_pool` | served; a path is at most the 255 bytes its length byte says, under the bound of the service ([`types.rs:87`](../capsule_vfs/src/protocol/types.rs#L87 "MAX_PATH_BYTES")), and a listing over 64 KiB leaves names out ([`types.rs:94`](../capsule_vfs/src/protocol/types.rs#L94 "MAX_LIST_BYTES")) |
| room in the store for the cache and the work files | 8192 names in all and 2048 made by one process, 1024 open handles and 512 of one process ([`types.rs:20`](../capsule_vfs/src/store/fdtable/types.rs#L20 "MAX_FILES")), 160 MiB in the files clients made, or a quarter of the memory of the machine where that is more ([`budget.rs:38`](../capsule_vfs/src/store/fdtable/budget.rs#L38 "DATA_BYTES_MAX")); past one the service answers ENOSPC | the probe keeps these counts and refuses the same way; what the test build reached is under Figures. The go tool makes every cache entry itself, so its names count against one process |
| file locks between go processes | whole-file locks of the file service ([`lock.rs:25`](../capsule_vfs/src/server/handlers/lock.rs#L25 "lock")) | `syscall.Flock` (patch 0021) |
| to rename a file onto an existing one | the replace byte of a rename ([`rename.rs:66`](../capsule_vfs/src/server/handlers/rename.rs#L66 "replace")) | sent (patch 0022) |
| file times, to mark a cache entry used | set-times of the file service, in milliseconds ([`settimes.rs:30`](../capsule_vfs/src/server/handlers/settimes.rs#L30 "settimes")) | `syscall.UtimesNano` (patch 0022) |
| cache files mapped into memory | no shared file mapping on NONOS | the go tool reads the file (patch 0020) |
| signals, to clean up on an interrupt | none delivered | the go tool names no signal (patch 0020) |
| its environment | the `env=` entries of the start block (patch 0006) | served; GOROOT must be set, since a `-trimpath` image names no tree, and GOCACHE or HOME, since nothing else names a cache directory |
| another toolchain, by exec | no exec on NONOS | refused as on js and wasip1 (patch 0020); run with `GOTOOLCHAIN=local` |
| telemetry counters and their uploader | mapped files and a child at every run | off on nonos (patch 0020) |
| modules from a network | `net.sockets` and `net.dns` | not run: the check builds with `GOPROXY=off` |
| to run what it built (`go run`, `go test`) | `MkProcSpawn` in its local form, as the Terminal starts a local build ([`userland/capsule_terminal/src/command/builtin/dev/start.rs:65`](../capsule_terminal/src/command/builtin/dev/start.rs#L65 "proc_spawn")) | not in the port: `StartProcess` starts signed programs alone, and a program `go build` wrote has no signature |

The tools call no function of the NONOS C library, so none is missing for
them and `userland/nonos_musl` is not changed.

## Test

`userland/nonos_go/test-std.sh [K...]` runs the tests of the standard library on
NONOS: per batch, a development image whose `go_tests` capsule
(`userland/capsule_go_tests`) runs the batch test binaries under QEMU, then
`gotests.py report` over the serial log of every batch, written to
`target/go-tests/`. `userland/capsule_go_proof` is the smaller check: one
native Go program that prints a `GO-PROOF PASS` or `GO-PROOF FAIL` line per
check.

`userland/nonos_go/test/probe.sh NONOS_GO_OUT TOOLS WORK` runs the tools of
`build-tools.sh` for `nonos/amd64` on an x86_64 Linux host, under
`tools/nonos_go_probe`: every SYSCALL instruction of every thread stops
under ptrace and is answered from `abi/syscalls.toml`, by the host for
memory, futexes and threads and by the probe for the clocks, the arguments,
child processes and the file service, over a directory that stands for the
store. It runs the tests of the rooted start in `syscall` (patch 0024), then
the go tool as go-test rooted at a run `/tmp/go/1.1` that holds the sources
`hello` reads: `go version`, `go env` from a hostile environment the runner
replaces, a build whose `go.env` names a CC and a GOCACHEPROG, EPERM with no
program started, nine starts it refuses with their errnos (one a run of the
whole GOROOT, over 2048 names), `compile.elf` and `link.elf` refusing
`GOARCH=riscv64` (patch 0023), `go build` of `test/hello` with no `link`
image packed, ENOENT at its named start, and with the whole pack, each tool
started by name, then the program it wrote, rooted at `child/run.0`. It fails when the output is not `test/go-build.expected`, or
when a call, file operation or service the probe has no answer for was asked.

The probe is not the kernel, and a run predicts a booted run and is not
one. It checks no signature and reads no manifest. It starts its first
program whatever its size, so `go version` runs here from a `go.elf` no
kernel starts on amd64; the report notes it. It starts a child in one
step, so it never refuses a spawn for the bytes in flight. Its store
counts a file by its length where the service counts what it allocated.

## Known gaps

- Signals: NONOS delivers no signal to a native program, so the runtime
  installs no signal handler. There is no SIGPROF, so a `runtime/pprof` CPU
  profile holds no samples, and `os/signal` delivers nothing; its tests are
  built for `unix` alone, and none run on nonos. Both need signal delivery
  in the kernel.
- `go build` on a booted NONOS: `compile.elf` (and `go.elf` on amd64) is
  over the 16 MiB an image may be to be started, and no seal puts the tools
  in a store with the three signed files each needs. No development image
  carries them, so there is no booted run and no steps file for one.
- A program `go build` wrote cannot be started from Go: the port has no
  local form of `MkProcSpawn`, so `go run` and `go test` build and then
  fail to start.
- A child is started on the default output route, which drops a write to a
  full inbox; the port does not ask for the route that makes the writer
  wait.
- A spawn refused ENOMEM is not tried again. The kernel refuses one when
  the spawns in flight would hold more than two calls at their bound, or
  when its heap is at the floor.

## Figures

On a 4-core cloud container, host Go 1.24.7, at b46ed37e2b:

| What | Command | Result |
|---|---|---|
| toolchain build, both targets' std | `userland/nonos_go/build.sh $OUT` | 215 s |
| toolchain size | `du -sh $OUT/go` | 283 MB, and 399 MB of build cache |
| hello world, `fmt.Println`, warm cache | `GOOS=nonos GOARCH=amd64 $OUT/go/bin/go build` | 0.22 s, 2 461 027 bytes, static PIE |
| the same for arm64 | `GOOS=nonos GOARCH=arm64 ...` | 0.23 s, 2 426 929 bytes, static PIE |

The standard library test totals come from `test-std.sh`, which boots one
image per batch, and are not taken on that container.

On a container of the same class, host Go 1.24.7, with patches 0001 to
0023, under the probe and on no booted kernel:

| What | Command | Result |
|---|---|---|
| the Go tools | `userland/nonos_go/build-tools.sh $OUT` | eight images, each passes the check; sizes in the table above |
| `go version`, `go build`, the program | `userland/nonos_go/test/probe.sh $OUT $OUT/tools $WORK` | the seven expected lines, nothing unanswered; the runner refuses `go run`, `-toolexec`, the external linker, a response file, an `@` argument, `go env` with no key, an unrooted start (EPERM), a run over 2048 names (E2BIG) and `-mod=mod` (EINVAL); a program `go.env` names is never started (EPERM); with no `link` image packed the build ends ENOENT at its named start; with the pack it starts compile, asm and link by name, each on a `[TOOL-START]` note with `image=<name>`, and writes `hello.elf` |
| the same build with an empty cache | `PROBE_COLD=1 userland/nonos_go/test/probe.sh $OUT $OUT/tools $WORK` | the probed tools build the 59 standard library packages too: nothing unanswered, and a `hello.elf` equal byte for byte to the one above. One process made at most 572 names of the 2048 it may, the store reached 4677 names of 8192, 63.8 MB of the 160 MiB in client files. The open handles stay far under the 1024 bound, between 15 and 20 in the runs so far: with `-p 2` that count follows the order of the parallel build and changes from run to run |
| `syscall` Flock and UtimesNano tests, `os` rename and file time tests with TestRootChtimes | each test binary under `tools/nonos_go_probe` | 6 of 6 and 11 of 11 pass |

## License

AGPL-3.0, like the rest of NONOS. The Go source the patches change keeps
The license of Go.
