# nonos_go: the patches, the build and the native check

This page covers the patches that add `GOOS=nonos`, how the toolchain is built, and the native system-call layer of the port and how it is checked.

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
| 0019 | `runtime`: heap reservations are kept outside the windows the broker maps |
| 0024 | `syscall`, `cmd/go`: the tool and named forms of a start below a file root, and the go-test runner |
| 0025 | `syscall`: a child is started on route Pipe, so a write to its full output waits for the parent instead of being dropped (EAGAIN on a non-blocking descriptor, EPIPE once the parent has gone); a start refused ENOMEM is asked again, up to eight times |
| 0026 | `syscall`, `internal/syscall/nonos`: the vfs and socket threads start at init and answer a caller in a `testing/synctest` bubble as a member of it, so a file or socket call from a bubble is no fatal error and keeps the bubble busy |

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
([`test/traps-x86_64.txt`](../test/traps-x86_64.txt)) and six on arm64 ([`test/traps-aarch64.txt`](../test/traps-aarch64.txt), which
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
