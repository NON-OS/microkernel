# ADR 0006, extended: the go runner and the named start, unit G4

**Status:** proposed, trust path, for a security review before it lands.
Part of the [go](0006-clang-lld-image-bound-go.md) page; it builds unit G4
of the [go run](0006-clang-lld-image-bound-go-run.md) page on the rule of
G2 and the capsule of G3. Its tests, reverts and open items are on the
[runner tests](0006-clang-lld-image-bound-go-runner-tests.md) page. A host
test or a probe run is a prediction of a booted run, not a claim of one.

## The trust boundary

The kernel decides the forms and roots a start of go-test may have. Its
tree has a pack, so the kernel refuses it the tool form, bytes it sends,
and admits the named form alone: an image the kernel carries, rooted
strictly below the child tree of the run. C2, only carried images in the
build root, is a kernel fact; the Go library keeps it too, starting
nothing but a tool by name once the runner admits a run. Both are on the
[starts](0006-clang-lld-image-bound-go-runner-starts.md) page. Every file
of the run, `go.env` among them, and the environment go-test was started
with are inputs, none trusted.

## Built

1. **The named arm of `MkProcSpawn`.** The named bit goes to its own arm
   before the routes or any other field are read
   ([`call.rs:53`](../src/syscall/microkernel/proc_spawn/call.rs#L53 "named::start")).
   On a release kernel the arm is EPERM with one `[CAP-DENY]` line and
   reads nothing ([`named.rs:110`](../src/syscall/microkernel/proc_spawn/named.rs#L110 "start")).
   The route is granted on a development kernel alone
   ([`named_rule.rs:38`](../src/security/local_build/named_rule.rs#L38 "GRANTED")).
   There the arm asks the gate of the rule, EPERM then EINVAL, before it
   reads a byte the request names
   ([`named.rs:78`](../src/syscall/microkernel/proc_spawn/named.rs#L78 "gate")),
   then the name and the root, each bounded by the word (`:79`, `:80`),
   then the rule: the root strictly below the child tree EINVAL, the name
   in the pack of the tree of the caller ENOENT (`:82`). Step 1 of the tool
   form follows (`:85`, EAGAIN for a fifth live child, EPERM for caps past
   the local ceiling), the hold of the arguments, the root and the name,
   counted from there on as the call keeps them (`:87`), the tree read
   again and EPERM unless it is the one the gate read (`:94`; the tree
   table is static and set before the caller runs, so this cannot fail
   today and stays as defence in depth), and the child from the bytes of
   the pack, never a copy from user memory (`:100`). The name and the root
   copied before the hold are bounded together by `UNHELD_MAX` at build
   time (`:42`). The tool form is EPERM to a caller of a tree with a pack,
   before step 1 (`tool.rs:50`, starts page).
2. **The line.** A named start prints `image=<name>` before the root,
   which stays the last field
   ([`src/security/local_build/tool_again.rs:105`](../src/security/local_build/tool_again.rs#L105 "image"),
   [`tool_child.rs:96`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/tool_child.rs#L96 "image")).
3. **The rooted start of the Go library** (patch 0024). `StartProcess` asks
   `MkFileRoot` of its own pid, with IPC alone
   ([`0024:1532`](../userland/nonos_go/patches/0024-syscall-cmd-go-tool-and-named-starts-and-the-go-test-runner.patch "FileRoot")).
   Unrooted it keeps the signed start of the four files. Rooted, a path
   `GOROOT/pkg/tool/nonos_ARCH/NAME.elf` is the named form, bit 10, any
   other the tool form, bit 9 (`0024:1562`, `ToolName` at `0024:1349`), the
   root `NONOS_FILE_ROOT` as the child sees it, else its working directory
   (`0024:1372`), the caps the bits of the local ceiling it holds
   (`0024:1388`). A fifth child not yet waited for is EAGAIN before the
   kernel is asked (`0024:1582`); a refusal is never asked again in another
   form. Once `NamedStartsOnly` is asked (`0024:1554`), any other path,
   and any start of an unrooted process, is EPERM before a file is read
   (`0024:1566`). `ToolName` is no trust boundary (starts page).
4. **The runner**, `cmd/go/internal/nonosrun`, imported by
   `cmd/go/internal/cfg` on nonos (`0024:72`), so its `init` (`0024:924`)
   decides the run before cfg or `internal/buildcfg` read the environment.
   `Plan` (`0024:729`) refuses in the order of the errno numbers:
   - EPERM: no root; `run`, `test`, `generate`, `get`, `install`,
     `tool` (`0024:673`) and any subcommand but `build`, `env`, `list`,
     `version`; `-toolexec` or `-exec` in any spelling, anywhere
     (`0024:675`); `-compiler` other than `gc`, and `-ldflags` that ask
     for the external linker, `-linkmode=external`, `-extld` or
     `-extldflags`, and `-asmflags`, `-gcflags` or `-ldflags` naming a
     response file, `@file`, which the tool would expand into flags unseen
     here (`responseFile` at `0024:347`), each read with quotes, `=`, a
     package pattern and a value in the next argument; and any argument
     or flag value that starts with `@`, quoted or not, as
     `-installsuffix`, which go hands to compile and link as an argument
     of its own (`atLead` at `0024:341`); all in `HandsOff`
     (`0024:301`, `0024:751`), a third wall behind the two of point 5;
     a root that holds `NoTool` (`0024:733`); `go env` that would ask the
     C compiler (`Costly` at `0024:149`, `0024:754`);
   - E2BIG: more than `NamesMax` = 2048 names below the root (`0024:658`,
     `0024:760`), or names it cannot count whole (`0024:757`). The count
     is the total the file service gives of the tree in one reply
     (`0024:931`, `TreeNames` at `0024:1673`); a reply that says its walk
     stopped short is E2BIG (`0024:1689`), and any error is no count
     (`Names` at `0024:561`), never a short one;
   - EINVAL: a flag before the subcommand; `build` or `list` without
     `-mod=readonly` or `-mod=vendor` (`0024:677`); `-p` past
     `JobsMax` = 2 (`0024:663`, `0024:248`).
   An admitted run gets `-p 2` when none is given, so with `hello.elf` it
   stays within the 4 live children of a tool, and the whole environment
   is replaced (`0024:938`, `Env` at `0024:93`): `CC`, `CXX`, `FC`, `AR`
   and `PKG_CONFIG` below `NoTool` (`0024:142`), never empty, as an empty
   value is read from `go.env`; `GOAUTH=off`, `CGO_ENABLED=0`, `GOENV=off`,
   `GOWORK=off`, `GOPROXY=off`, `GOSUMDB=off`, `GOTOOLCHAIN=local`,
   `GOTELEMETRY=off`, `GOFLAGS=-buildvcs=false`, `HOME=<run>/home`, and
   `GOROOT`, `GOCACHE`, `GOTMPDIR`, `TMPDIR` (`0024:116`), `GOPATH` and
   `NONOS_FILE_ROOT` below `<run>/child/build`, the one root compile, asm
   and link share (C2). A refused run ends with the errno as exit code and
   one `go-test: refused, <ERRNO>: <why>` line.
5. **The tools on NONOS.** The linker on NONOS never links externally:
   external linking, asked for by `-linkmode=external` or forced by any
   mode `mustLinkExternal` names, is refused (`0024:1101`, the rule at
   `0024:1137`), and so is any start of a host linker (`extld`,
   `0024:1108`) or archiver (`0024:1112`), whatever `-extld`, `-extar` or
   `-extldflags` say. compile, asm and link expand a response file only
   as go writes one for a long command line: the sole argument, a file
   named `args*` in the temporary directory both share, expanded once;
   an argument that starts with `@` anywhere else, or in that file, ends
   the tool (`0024:965`, `nonosArgs` at `0024:1003`). The kernel still
   bounds what any of them can start.

## Why the runner sits in the init of a package cfg imports

`cmd/go/internal/cfg` and `internal/buildcfg` read the environment in
their variable initializers. A package is initialized after every package
it imports, and among ready packages the one first by import path is
initialized first; `cmd/go/internal/nonosrun` imports only what
`internal/buildcfg` imports and sorts before it. The probe shows it: a run
started with `GOEXPERIMENT=nosuch`, which `internal/buildcfg` would reject,
`GOFLAGS=-toolexec=/x`, `CGO_ENABLED=1` and another `GOROOT` prints the
fixed values from `go env`.
