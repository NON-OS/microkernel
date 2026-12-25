# go build on a booted image: what stands between the built tools and a run

Status: design proposal. Nothing here is built. Release row O-R11 in
[docs/release/0.9.4/os-apps.md](../release/0.9.4/os-apps.md) tracks it. This page is for whoever
decides the changes to the spawn bound and to the development seal; both are on the trust path, so
they are written here and not made.

## What exists

`userland/nonos_go/build-tools.sh` builds the go tool, the compiler, the assembler and the linker as
static PIE programs for `nonos/amd64` and `nonos/arm64`, and `userland/nonos_go/test/probe.sh` runs
the amd64 four on a Linux host under `tools/nonos_go_probe`: `go version`, then `go build` of a
module of two packages, then the program that build wrote. That run is a prediction. It finds
every call answered, and it finds the four things below, each of which stops a booted run.

| Image | nonos/amd64, bytes | nonos/arm64, bytes |
|---|---|---|
| `go.elf` | 13 197 604 | 12 124 452 |
| `compile.elf` | 26 550 564 | 24 903 972 |
| `asm.elf` | 5 759 268 | 5 570 852 |
| `link.elf` | 6 246 692 | 5 898 532 |

## 1. The compiler is over the spawn bound

The kernel copies the image of a child from the caller and takes at most 16 MiB
([`bounds.rs:27`](../../src/syscall/microkernel/capsule_load/bounds.rs#L27 "ELF_MAX")). `compile.elf`
is over it on both machines, built with no symbol table and no DWARF; `go.elf` is under it. The
bound is not free to move: all spawns in flight together may hold two calls at their bound
([`bounds.rs:78`](../../src/syscall/microkernel/capsule_load/bounds.rs#L78 "IN_FLIGHT_MAX")), a limit
that keeps spawns side by side from taking the kernel heap to its floor, and the same file is
mounted by the kernel proofs.

Three ways, none measured on a booted kernel:

- **Raise the bound to 32 MiB.** The compiler fits. Two spawns in flight then hold 64 MiB of kernel
  heap and not 32; the heap floor check and the proofs that mount `bounds.rs` move with it.
- **Raise it for development kernels alone,** under the feature that carries the tools. A release
  kernel keeps 16 MiB, and the Go tools then start on development images only.
- **Make the compiler smaller.** Patch 0023 leaves out of a compiler and a linker built for nonos
  the back ends of every machine but amd64 and arm64. The compiler went from 29 815 076 to
  26 534 180 bytes on amd64 and from 27 984 164 to 24 903 972 on arm64, still 9.3 MiB and 7.8 MiB
  over. What is left is the compiler itself and the tables the Go runtime reads, so no further
  cut of this kind brings it under 16 MiB. The go tool is built without module download over
  HTTP, the checksum database and telemetry (`cmd_go_bootstrap`), all of which the go-test runner
  turns off: that took `go.elf` on amd64 from 17 465 636 to 13 197 604 bytes.

The bound stays a decision of the trust path:
[ADR 0006, Go](../../adr/0006-clang-lld-image-bound-go.md) writes how the go tool would start the
compiler under the tool form, and what that asks of the bound.

## 2. No seal puts the tools in a store

`syscall.StartProcess` reads the image and three signed files beside it (certificate, manifest,
attestation trailer) and hands all four to `MkProcSpawn`. The development seal already signs
programs that way for the Go test binaries, as variants of one capsule identity
([`go_tests.py:57`](../../tools/nonos_seal/go_tests.py#L57 "prepare")). The same module shape fits the
four tools: a `[store]` setting a release seal refuses, the tools signed under a development
capsule identity with ProcessSpawn, IPC, Memory and FileSystem, each manifest asking for the same
set because a child starts with the required set of its manifest.

The call carries the bytes of the four files and no path, so the tools can sit where the go tool
looks for them: `GOROOT/bin/go.elf` and `GOROOT/pkg/tool/nonos_ARCH/`.

## 3. The tree does not fit one store

The file service loads at most 96 MiB of store
([`nonos-store-pack:59`](../../tools/nonos-store-pack#L59 "MAX_PAYLOAD")), and the rest of a
development store takes about 16 MiB of it
([`gotests.py:145`](../../userland/nonos_go/gotests.py#L145 "BATCH_BYTES")). The GOROOT that
`build-tools.sh` lays out is 102 MiB for amd64 and 98 MiB for arm64: 53 MiB of tools on amd64
and 48 MiB of standard library sources in 3966 files. The go tool reads the sources of every package a build imports, to name its cache
entries, so they cannot be left out whole. A store for this run carries the tools and the sources
of the packages the test module imports (59 for the module of `probe.sh`), not all of `src`.

## 4. The program that was built cannot be started from Go

A program `go build` wrote has no certificate. NONOS starts such a program in the local form of
`MkProcSpawn`, with a tag this machine makes over the image and its capabilities
([`userland/capsule_terminal/src/command/builtin/dev/start.rs:92`](../../userland/capsule_terminal/src/command/builtin/dev/start.rs#L92 "proc_spawn")),
inside a ceiling of CoreExec, IPC, Memory and FileSystem
([`rules_admit.rs:39`](../../src/security/local_build/rules_admit.rs#L39 "LOCAL_CEILING")). The Go
port has no local form, so `go run` and `go test` build and then fail to start. Two ways:

- the Terminal starts it, as `nonos dev run` starts a local build; the booted check then types the
  program name at the console after `go build` ends;
- `syscall.StartProcess` falls back to the local form for an image with no certificate, which
  needs LocalSign in the manifest of the go tool. That widens a development capsule and is a
  decision of its own.

## Smaller findings

- The port starts a child on the default output route, where a write to a full inbox is dropped
  ([`mod.rs:29`](../../src/process/stdio_route/mod.rs#L29 "Own")). The pipe route makes the writer
  wait, and the port would then have to write again on EAGAIN. Until then a long compiler error can
  lose lines.
- A build with an empty cache compiles 59 standard library packages for the test module and
  starts 115 tools. Under the probe it ends well. On NONOS each start copies an image into the
  kernel, and a spawn that would pass the bytes in flight of item 1 is refused ENOMEM
  ([`hold.rs:39`](../../src/syscall/microkernel/capsule_load/hold.rs#L39 "hold")). Two spawns at
  their bound are admitted together, so `go build -p 2` is refused only when a spawn of another
  capsule is in flight in the same moment, or when the kernel heap is at its floor; a build with
  `-p 3` or more can be refused by its own third tool. The port does not start the tool again: it
  needs a bounded wait and a second try, or the check runs with `-p 2` on an image where nothing
  else spawns.
- The store lets one process make 2048 names and all clients together keep 160 MiB
  ([`budget.rs:38`](../../userland/capsule_vfs/src/store/fdtable/budget.rs#L38 "DATA_BYTES_MAX")). The
  go tool makes every cache entry itself. The probe keeps the same counts: the build with an empty
  cache, with patch 0023, had one process make at most 572 names and reached 63.8 MB in client
  files, by the length of each file, where the service counts what it allocated.

## The booted check, once 1 to 3 are decided

A development image with the tools sealed in, driven with `tools/nonos-drive`: enter the passphrase, open the
Terminal console, run `go version`, then `go build -o hello.elf .` in the module directory with
`GOFLAGS=-mod=mod GOPROXY=off GOTOOLCHAIN=local`, then start `hello`. The expected output is
`userland/nonos_go/test/go-build.expected`, with `nonos/arm64` in the first line on an arm64 image.
No steps file is written before the image exists: the keys it types depend on how the tools are
started, which item 2 decides.
