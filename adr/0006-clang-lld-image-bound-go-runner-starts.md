# ADR 0006, extended: the go runner starts no program but a tool by name

**Status:** proposed, trust path, for a security review before it lands.
Part of the [go runner](0006-clang-lld-image-bound-go-runner.md) page,
unit G4. It keeps decision 3 of the [go](0006-clang-lld-image-bound-go.md)
page and C2 of the [go run](0006-clang-lld-image-bound-go-run.md) page:
every child in the shared build root is a tool image the kernel carries.
Its tests and reverts are on the
[runner tests](0006-clang-lld-image-bound-go-runner-tests.md) page. Patch
0024 is cited as `0024:NN`, its
[file](../userland/nonos_go/patches/0024-syscall-cmd-go-tool-and-named-starts-and-the-go-test-runner.patch "patch 0024").

## The class it closes

`go env` with no key, or with `GOGCCFLAGS`, makes the go tool start `$CC`
to learn its flags, whatever `CGO_ENABLED` says. `GOENV=off` still reads
`$GOROOT/go.env`, and `GOROOT` is in the build root, which a child
writes. A path that is no tool was started in the tool form from the
bytes of `<path>.elf`, which the kernel admitted to go-test below the
child tree. A file of the run then ran in the build root beside compile,
with CoreExec, IPC, Memory and FileSystem. `CC` is one of a class: the
cache program `GOCACHEPROG`, the version control tools, `GOAUTH`, and any
program a later go starts.

## The kernel refuses the tool form to a pack tree

A caller whose tool tree has a pack starts its children by name alone:
the tool form, bit 9, is EPERM with one `[CAP-DENY]` line
([`tool.rs:50`](../src/syscall/microkernel/proc_spawn/tool.rs#L50 "refuses_tool_form")).
The arm asks it right after the start rule and before step 1, the hold
or any byte the request names. The decision is pure
([`named_only.rs:36`](../src/security/local_build/named_only.rs#L36 "refuses_tool_form")):
the tree has a pack among `PACKS`, by the compare the named lookup makes
(`:30`). The tree is the one of the signed namespace of the caller, which
the kernel sets at its install
([`src/kernel_core/process_spawn/capsule_spawn/runner/install/tool_finish.rs:57`](../src/kernel_core/process_spawn/capsule_spawn/runner/install/tool_finish.rs#L57 "tool_tree"));
the library does not choose it. The rule reads no root, no order of
starts and no record, so it answers the three objections an earlier
draft of this page raised against a rule on roots. It stays out of
`start_rule::admits`, which the gate of the named arm asks
([`named_rule.rs:98`](../src/security/local_build/named_rule.rs#L98 "gate")):
there it would refuse the named starts of the same caller.

Nothing in G4 needs the tool form from go-test: the runner admits
`build`, `env`, `list` and `version`, none of which starts the program it
builds, and the probe starts `hello.elf` itself, as the booted steps
would. C6, go-test starting `hello.elf`, needs a relaxation: the tool
form from a pack tree admitted for a root under `<run>/child/run.`
alone, never the build root. It is open on the runner tests page.

## The library starts no other program

- `syscall.NamedStartsOnly` sets a hold under the lock of the children,
  once, never undone (`0024:1554`).
- `spawnProgram` reads it first (`0024:1566`): a path that `ToolName`
  does not name is EPERM before the root is asked or a file is read; an
  unrooted process is EPERM for a tool too (`0024:1573`), so the
  hold is the named form or nothing, never the signed start.
- The runner asks it in its `init` as soon as `Plan` admits the run,
  before the environment is set (`0024:937`). Every start the go tool
  makes goes through `StartProcess`, the one caller of `spawnProgram`.
- `ToolName` (`0024:1349`) is no trust boundary: it takes any
  directory that ends in `/pkg/tool/nonos_amd64` or
  `/pkg/tool/nonos_arm64`. What it names is safe only because the named
  form carries no bytes. A fallback from ENOENT to the tool form, or any
  start of the bytes at such a path, is a change a review refuses.

## Defence in depth

- **The C toolchain names nothing.** `Env` sets `CC`, `CXX`, `FC`, `AR`
  and `PKG_CONFIG` to names below `NoTool`, `/nonos/no-tool`
  (`0024:142`, `0024:97`), and `GOAUTH=off` (`0024:101`).
  They are never empty, as the go tool reads `go.env` for a variable that
  is empty, and `Plan` refuses a root that holds `NoTool`
  (`0024:733`), so no file of a run is at those names.
  `GOCACHEPROG` and the version control tools are not set: no value of
  `GOCACHEPROG` names nothing but the empty one, which `go.env` fills.
  The library and the kernel hold them.
- **`go env` that asks the C compiler is EPERM**: no key, or
  `GOGCCFLAGS`, `PKG_CONFIG` or a `CGO_` flag key (`Costly` at
  `0024:149`, `0024:149CALL`). A check of `go.env` against the
  bytes of the pack was weighed and not built: it guards one file, and the
  walls above cover the class.
