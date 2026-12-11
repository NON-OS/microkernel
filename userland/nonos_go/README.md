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
`userland/capsule_go_proof/build.sh` holds the proof program to the same
check before it writes it, for the make build and the Nix build alike.
`test/run.sh [out [arch]]` checks the same for `test/native` and for the
proof program, that every entry the list names is in the program, and that
`test/trap`, which traps in assembly of its own, is refused. Nothing is
run, so it is the same check for both machines; the build machine runs no
arm64 program.

## Test

`userland/nonos_go/test-std.sh [K...]` runs the tests of the standard library on
NONOS: per batch, a development image whose `go_tests` capsule
(`userland/capsule_go_tests`) runs the batch test binaries under QEMU, then
`gotests.py report` over the serial log of every batch, written to
`target/go-tests/`. `userland/capsule_go_proof` is the smaller check: one
native Go program that prints a `GO-PROOF PASS` or `GO-PROOF FAIL` line per
check.

## Known gaps

- Signals: NONOS delivers no signal to a native program, so the runtime
  installs no signal handler. There is no SIGPROF, so a `runtime/pprof` CPU
  profile holds no samples, and `os/signal` delivers nothing; its tests are
  built for `unix` alone, and none run on nonos. Both need signal delivery
  in the kernel.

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

## License

AGPL-3.0, like the rest of NONOS. The Go source the patches change keeps
The license of Go.
