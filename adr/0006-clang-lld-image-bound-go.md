# ADR 0006, extended: the go tool on NONOS and the compiler it starts

**Status:** proposed, trust path (spawn, capabilities, roots): only the
tree of decision 2 is built, the rest lands after a security review of
each step. It extends [ADR 0006](0006-clang-lld-image-bound.md) to `go build`,
row O-R11; built and measured so far: [`userland/nonos_go`](../userland/nonos_go/README.md),
[proposal](../docs/proposals/go-build-on-a-booted-image.md).

**Built, step G1:** the tree of decision 2, `/tmp/go` and its names, in
the kernel ([`tool_trees.rs:46`](../src/security/local_build/tool_trees.rs#L46 "systems.nonos.tool.go-test"))
and vfs ([`tool_trees.rs:26`](../userland/capsule_vfs/src/store/owned/tool_trees.rs#L26 "TOOL_TREES")).
Built, step G3: its dev-only capsule `userland/capsule_go_test`. The review of this page asked
for changes, applied here and on the [go run](0006-clang-lld-image-bound-go-run.md) page.

## Context

`build-tools.sh` builds the go tool, compile, asm and link for
`nonos/amd64` and `nonos/arm64`. With patch 0023, which takes the back
ends of the other machines out of the compiler and the linker, the amd64
images are 17 428 772 (go), 26 534 180 (compile), 5 759 268 (asm) and
6 234 404 (link) bytes. Under `tools/nonos_go_probe` the four build the
module `userland/nonos_go/test/hello` and its program runs: a prediction,
not a booted run.

Unlike cc-test and rustc-test, the go tool cannot keep its compiler in its
own process. It starts every compile, asm and link as a child
(`go1.27.4/src/cmd/go/internal/work/shell.go:626`), and the compiler keeps
its state in package variables and ends by `os.Exit`
(`go1.27.4/src/cmd/compile/internal/base/base.go:17`), so a second compile
in the same process is not a form the Go source supports. A build of
`hello` with a warm cache starts 6 tools; with an empty one it also
compiles the 59 standard library packages `hello` imports, each in a child.

The compiler is over `ELF_MAX`, 16 MiB
([`bounds.rs:27`](../src/syscall/microkernel/capsule_load/bounds.rs#L27 "ELF_MAX")),
by 9.3 MiB on amd64. What is left is its own code, the function tables
the Go runtime reads and 2.8 MB of relative relocations; no cut of the
same kind brings it under the bound.

## Proposed decision

1. **go-test, a tool of a development kernel.** The go tool is linked
   into a development kernel as cc-test is and started by `MkToolRun`
   ([`spec.rs:100`](../src/userspace/tool_capsules/spec.rs#L100 "spawn_with_args")),
   so `ELF_MAX` does not bound it. Dev-only, under `nonos-dev-attest`;
   no release image carries it.
2. **A tree of its own.** `/tmp/go` joins `TOOL_TREES` in the kernel
   ([`tool_trees.rs:32`](../src/security/local_build/tool_trees.rs#L32 "TOOL_TREES"))
   and in vfs
   ([`tool_trees.rs:26`](../userland/capsule_vfs/src/store/owned/tool_trees.rs#L26 "TOOL_TREES")),
   with the namespace `systems.nonos.tool.go-test`, the service
   `tool.go-test` and its reply name. Each run is rooted at
   `/tmp/go/<boot>.<n>` by the rule of the
   [root](0006-clang-lld-image-bound-root.md) page.
3. **One child root for the build.** compile, asm and link read the
   standard library sources, the build cache and the work directory the go
   tool writes for them, so they share one root strictly below the child
   tree of the run, as step 2 of the tool form on the
   [start](0006-clang-lld-image-bound-start.md) page asks. go-test unpacks
   there a pruned `GOROOT/src`, `pkg/include`, `go.env` and `VERSION` from
   the pack it carries, and sets `GOCACHE` and `GOTMPDIR` below it. A child
   that writes that root changes the inputs of the same run only; the next
   run is unpacked afresh. One shared writable root departs from condition
   9 of the [root](0006-clang-lld-image-bound-root.md) page, justified only
   because every child in it is a kernel-carried tool image, as the kernel
   [keeps](0006-clang-lld-image-bound-go-runner-starts.md); `hello.elf` gets `child/run.0`.
4. **The tool images never come from the store.** The go tool finds a
   tool by its path, `GOROOT/pkg/tool/nonos_ARCH/<name>.elf`. In a tool
   run the Go port starts a path under that directory from the image of
   that name the development kernel carries, by a tool child form of
   `MkProcSpawn` that names the image and sends no bytes; any other name is
   ENOENT. The pack is keyed by the `ToolTree` of the caller, so cc-test
   asking `compile` is refused. The kernel copies the image from its own
   memory, as `MkToolRun` does, so `ELF_MAX` and the bytes in flight
   ([`bounds.rs:78`](../src/syscall/microkernel/capsule_load/bounds.rs#L78 "IN_FLIGHT_MAX"))
   do not apply, and a child that writes the tree cannot change what the
   next start of the compiler runs. This form is new and is the decision
   this page asks the review for; the other way, raising the bound for the
   tool form, is weighed below.
5. **Each child is a local build.** compile, asm and link are held to
   `LOCAL_CEILING`
   ([`rules_admit.rs:39`](../src/security/local_build/rules_admit.rs#L39 "LOCAL_CEILING")),
   start nothing and mint nothing; they hold CoreExec, IPC, Memory and
   FileSystem, the whole of `LOCAL_CEILING`.
   At most `TOOL_CHILDREN` live children
   ([`child_bounds.rs:25`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/child_bounds.rs#L25 "TOOL_CHILDREN")):
   the run uses `go build -p 2`.
6. **What the build writes is started like cc-test starts its tests.**
   `hello.elf` goes through the tool form of the start page, a local
   build in a root below the child tree.
7. **No network and no other files.** The runner fixes the environment
   and refuses the subcommands that run other code (go run page);
   `CAPSULE_IPC_PEERS := vfs_pool`, and `GOPROXY=off`, `GOTOOLCHAIN=local`
   and telemetry off (patch 0020) as defence in depth. The build reads
   nothing outside the run root and opens no socket; go-test asks for no
   network capability.

## Options weighed for the compiler image

| Option | Why not chosen |
|---|---|
| raise `ELF_MAX` to 32 MiB for every spawn | two spawns in flight hold 64 MiB of kernel heap; every proof that mounts `bounds.rs` moves; a release kernel would change for a dev-only run |
| raise it for the tool form alone | the image still passes from user memory, so a child that writes the tree changes the next compiler; the in-flight sum still grows |
| the compiler staged in frames, ADR 0004 | the installer alone takes that path until a later record raises the bound of ProcessSpawn |
| compile, asm and link in the process of go-test | not a form the Go source supports, as above |

## Booted check, once built

One run, `go-test build`, as the [go run](0006-clang-lld-image-bound-go-run.md)
page sets it: unpack, `go version`, `go build -p 2 -o hello.elf .`, start
`hello.elf`, print its lines. The Terminal itself, unrooted, would get
ENOENT under `/tmp/go`, so no step runs `go` from the Terminal. Expected:
`userland/nonos_go/test/go-build.expected`, with `nonos/arm64` on an arm64
image, and one `[TOOL-START]` line per child, each with `image=<name>`.

## Tests the implementation brings

| Test | What it proves |
|---|---|
| `kernel_proofs`, the tool child form | a name outside the pack is ENOENT; cc-test asking `compile` is refused; a caller that is no registered tool start, a local build or an unrooted caller is EPERM; EPERM before EINVAL before ENOENT; the image comes from kernel memory, with no copy from user memory |
| `form_word_tests` | the named form bit is distinct from the `elf_len == 0` EINVAL of step 2 of the start page |
| `hello.elf` in `child/run.0` | its open of `GOCACHE` is ENOENT |
| vfs, the tree `/tmp/go` | the tree tests of cc-test, for the third tree |
| `userland/nonos_go/test/probe.sh` | the bounded build ends with the compiler started by name and `hello.elf` written; a path under `pkg/tool` with no image in the pack is refused |
| the steps of go-test | booted: the lines of `go-build.expected` and the `[TOOL-START]` lines |
