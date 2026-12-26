# ADR 0006, extended: the go tool, the changes its review asked

Part of the [go](0006-clang-lld-image-bound-go.md) page. Design only,
nothing on this page is built beyond the tree of G1, the rule of G2,
which no call site reads yet, and the capsule of G3. The security review of
the go page approved it with the changes below; each is a condition on the
code unit named with it. The run of a tool and the root of a child are on
the unit 7 pages ([side run](0006-clang-lld-image-bound-plan-side-run.md),
[side child](0006-clang-lld-image-bound-plan-side-child.md)); the two agree.

## C1. The named-image tool child form

- **Keyed by the tree of the caller.** The pack a name is looked up in is
  the one of the `ToolTree` of the caller: go-test finds `compile`, and
  cc-test asking `compile` is refused, with a test.
- **One order.** `start_rule::admits` with `Form::Tool`
  ([`start_rule.rs:90`](../src/security/local_build/start_rule.rs#L90 "Form::Tool"))
  first, EPERM; then the form word, EINVAL; then the name lookup, ENOENT.
- **A form of its own.** A distinct form bit or field, never the
  `elf_len == 0` of step 2 of the tool form on the
  [start](0006-clang-lld-image-bound-start.md) page, which stays EINVAL; a
  `form_word_tests` case holds the two apart. Beside the bit, only the
  stdio routes the routes word reads; the elf field carries the name, 1 to
  [`NAME_MAX`](../src/security/local_build/named_word.rs#L38 "pub const NAME_MAX")
  bytes, checked EINVAL before the name is read from user memory.
- **Rooted as every child.** Step 1 of the
  [route](0006-clang-lld-image-bound-plan-route.md) holds the named form
  strictly below `<run>/child/`, as it holds the tool form; siblings there
  are kept apart by the runner, not the kernel.

## C2. One shared writable build root

compile, asm and link share one root, a departure from condition 9 of the
[root](0006-clang-lld-image-bound-root.md) page, which gives each child a
root of its own. It is justified only because every child in that root is
a tool image the kernel carries, never bytes a child wrote; the kernel
and the Go library of go-test keep it ([starts](0006-clang-lld-image-bound-go-runner-starts.md)). `hello.elf`,
user code, starts in the disjoint root `<run>/child/run.0`; a test that its
open of the `GOCACHE` path is ENOENT.

## C3. The runner fixes the build

The runner sets `CGO_ENABLED=0`, `-buildvcs=false`, `GOENV=off`,
`GOWORK=off`, `HOME` under the run root, and `-mod=readonly` or
`-mod=vendor`. It refuses `-toolexec` and `-exec`, and the subcommands
`run`, `test`, `generate`, `get`, `install` and `tool`. Its Capsule.mk
names `CAPSULE_IPC_PEERS := vfs_pool`; `GOPROXY=off` stays as defence in
depth.

**go-test is a third LocalSign holder** (G3). The docstring of
[`cap_audit_local_sign.py`](../scripts/cap_audit_local_sign.py#L17 "holder of LocalSign"),
the `TOOLS` of
[`local_sign_sites.py`](../scripts/local_sign_sites.py#L34 "TOOLS")
and of
[`check_tool_start_caps.py`](../scripts/check_tool_start_caps.py#L50 "TOOLS")
gain it. Its children hold CoreExec, IPC, Memory and FileSystem, the
whole of `LOCAL_CEILING`
([`rules_admit.rs:39`](../src/security/local_build/rules_admit.rs#L39 "LOCAL_CEILING")).

## C4. The start line

The `[TOOL-START]` line of a named start carries `image=<name>`, and its
measurement is checked against one fixed when the kernel is built.

## C5. The bound

- **Cache.** A warm build cache carried in the pack, the recommended
  choice; else the figures of a cold build are stated.
- **A pruned unpack.** Only the `.go` files that are not tests, `.s` and
  `.h`, with the names and bytes measured. The whole `GOROOT/src` is 3966
  files and 48 MiB, over the names one owner may hold
  ([`budget.rs:40`](../userland/capsule_vfs/src/store/fdtable/budget.rs#L40 "NAMES_PER_OWNER")),
  2048.
- **Per run** at most 2048 names, and at most `TOOL_CHILDREN` = 4 live
  children
  ([`child_bounds.rs:25`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/child_bounds.rs#L25 "TOOL_CHILDREN")):
  `-p 2` and `hello.elf`.
- **No heap copy, or the heap floor.** The named form maps the image
  straight from its read-only piece; else it keeps the heap-floor half of
  [`src/syscall/microkernel/capsule_load/bounds.rs:99`](../src/syscall/microkernel/capsule_load/bounds.rs#L99 "hold_admitted").
  Condition 7: one kernel copy, measured and mapped from the same buffer.
- **The root page moves.** Its tool child held to 16 MiB, under condition
  10, is amended for the named form, which carries no image from user
  memory.
- **The entry** is `SANDBOX_CAPS | serial_debug_cap() | tool_start_caps()`,
  as cc-test
  ([`lang_tests.rs:91`](../src/userspace/tool_capsules/lang_tests.rs#L91 "tool_start_caps")),
  on the free ports 5270 and 5271.

## C6. One run, no resume

go-test drops `resume`, as the unit 7 runners do. `go-test build` is the
one run: unpack, `go version`, `go build`, start `hello.elf`, print its
lines. The runner is the `main` of go-test wrapping `cmd/go`. It learns its
root by the start rule the C library and Rust std share (side run page,
A2); the units of go-test wait for conditions 2 and 3. The booted check as
first written could not work: the Terminal, unrooted, gets ENOENT under
`/tmp/go`.

## C7. A development kernel alone

The table of named images and the compile, asm and link pieces are under
`cfg(all(feature = "nonos-dev-attest", feature = "nonos-capsule-go-test"))`,
the table empty otherwise. The cfg list of `SANDBOX_CAPS`
([`spec.rs:65`](../src/userspace/tool_capsules/spec.rs#L65 "cfg")) gains
the feature. The Capsule.mk bits go only in `CAPSULE_DEV_OPTIONAL_CAPS`,
with `CAPSULE_DEV_ONLY := 1`.

## Next units

- G2, built: [`named_rule.rs`](../src/security/local_build/named_rule.rs#L117 "pub fn decide"),
  the pure rule of C1, keyed by the `ToolTree` of the caller, one pack to a tree
  ([`image_in`](../src/security/local_build/named_pack.rs#L60 "pub fn image_in")), its own bit
  ([`NAMED_FORM`](../src/security/local_build/named_word.rs#L24 "pub const NAMED_FORM")); the root of the child
  held by the rule of the tool form between the word and the name ([`named_rule.rs:122`](../src/security/local_build/named_rule.rs#L122 "child_root"));
  EPERM to every caller on the one route a kernel build can name ([`ROUTE`](../src/security/local_build/named_rule.rs#L49 "pub const ROUTE")),
  until G4 grants it ([`GRANTED`](../src/security/local_build/named_rule.rs#L38 "pub const GRANTED")).
  No call site reads it, only a kernel built with go-test carries a pack, and `MkProcSpawn` answers
  the named bit EPERM before its routes
  ([`form.rs:73`](../src/syscall/microkernel/proc_spawn/form.rs#L73 "routes_word")).
- G3, built: [`capsule_go_test`](../userland/capsule_go_test/Capsule.mk) (ports 5270, 5271), its
  `lang_tests.rs` entry, the lists of C3, `test_go_test_dev_caps.py`, the pack.
- G4, for review: [go runner](0006-clang-lld-image-bound-go-runner.md), the
  named arm granted on a development kernel, the tool and named forms in the
  Go port, the runner, `probe.sh` starting by name, `go-test.steps`.
