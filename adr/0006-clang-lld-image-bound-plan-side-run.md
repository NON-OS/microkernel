# ADR 0006, plan: unit 7, the run of a tool and its end

Part of the [plan](0006-clang-lld-image-bound-plan.md) of ADR 0006. Design,
the start header refusal of A2 alone built: conditions 2 and 3 of the
[conditions](0006-clang-lld-image-bound-plan-conditions.md), left open on
the [side](0006-clang-lld-image-bound-plan-side.md) page. The vfs removal
is on the [reclaim](0006-clang-lld-image-bound-plan-side-reclaim.md) page,
the rest on the [child](0006-clang-lld-image-bound-plan-side-child.md) page.

## A1. `resume` is dropped (condition 2). Not trust path

Every start of a tool gets a fresh root: the boot word, drawn once
([`tool_finish.rs:35`](../src/kernel_core/process_spawn/capsule_spawn/runner/install/tool_finish.rs#L35 "BOOT")),
and a count that only grows
([`tool_finish.rs:50`](../src/kernel_core/process_spawn/capsule_spawn/runner/install/tool_finish.rs#L50 "fetch_add")).
A resume reads a place file an earlier process wrote, which a fresh root
exists to forbid.

- **Not taken: a resume the kernel admits**: a new word on
  [`sys_tool_run`](../src/syscall/microkernel/tool_run.rs#L44 "sys_tool_run"),
  a table of ended runs, one root held by two processes in turn.
- **Taken: every run starts at step 0.** With no word, every step runs in
  one run. `N` stays, from step N in a fresh run; no steps file uses it.
  `resume` is a usage error, exit 2, as any other word
  ([`runner.c:72`](../userland/nonos_llvm/cc/runner.c#L72 "resume"),
  [`runner.rs:30`](../userland/nonos_rustc/drive/runner.rs#L30 "resume")).
  [`place`](../userland/nonos_llvm/cc/runner.c#L35 "place") and
  [`resumed`](../userland/nonos_llvm/cc/runner.c#L44 "resumed") go, and
  with them the `CRASH` line, whose only source they are
  ([`runner.c:53`](../userland/nonos_llvm/cc/runner.c#L53 "CRASH"),
  [`runner.rs:37`](../userland/nonos_rustc/drive/runner.rs#L37 "CRASH"));
  `SUMMARY` keeps its form, its crash count 0. `place.rs` keeps `Counts`
  alone, renamed `counts.rs`.
- **The steps files are files of unit 7.**
  [`cc-test.steps`](../userland/nonos_llvm/test/cc-test.steps#L73 "cc-test resume")
  and
  [`rustc-test.steps`](../userland/nonos_rustc/test/rustc-test.steps#L74 "rustc-test resume")
  lose every round of `resume` with its `libctest1` and Ctrl-C: one
  `type:cc-test` with `wait:900`, one `type:rustc-test` with `wait:1800`,
  then the `until:SUMMARY total` each already ends with.

Why a restart is acceptable: a step that ends the process ends the run with
no `SUMMARY` line, so the steps file fails at `until:SUMMARY total`, and
serial.log holds the `RUN` line of the step and the line that ended it. A
crash is a failure to fix first, so later counts, which resume gave,
decide no verdict.

## A2. The exclusive create of the run

**The library learns the root. Not trust path. Built.** A tool start gives an
argument vector and no start header
([`spec.rs:114`](../src/userspace/tool_capsules/spec.rs#L114 "tool_words")),
so the runner has no working directory to learn its root from. The C
library ([`crt1.c:83`](../userland/nonos_musl/overlay/crt/crt1.c#L83 "cwd="))
and the Rust std PAL
([`nonos.rs:80`](../toolchain/nonos-std/sys/args/nonos.rs#L80 "cwd="))
gain one start rule: when the header names no `cwd=` and `MkCapCheck` says
the process holds IPC, ask `MkFileRoot` of the own pid
([`file_root.rs:37`](../src/syscall/microkernel/process/file_root.rs#L37 "sys_file_root"),
IPC by [`syscalls.toml:806`](../abi/syscalls.toml#L806 "desc.MFRT")), and
take a root it answers as the working directory. No root, or any error,
leaves `/`, as today. It is the answer vfs already asks for each request
([`root_ask.rs:67`](../userland/capsule_vfs/src/server/fs_gate/root_ask.rs#L67 "mk_file_root")).
Built in C as
[`crt1.c:99`](../userland/nonos_musl/overlay/crt/crt1.c#L99 "start_root") and
[`start_root.h:16`](../userland/nonos_musl/overlay/crt/start_root.h#L16 "start_root"),
and in Rust as
[`nonos.rs:96`](../toolchain/nonos-std/sys/args/nonos.rs#L96 "start_dir") and
[`start_dir.rs:36`](../toolchain/nonos-std/sys/pal/nonos/start_dir.rs#L36 "start_dir").

**A tool start refuses a start header. TRUST PATH. Built.** Both
libraries read a first word equal to the header as one
([`crt1.c:79`](../userland/nonos_musl/overlay/crt/crt1.c#L79 "HEADER"),
[`nonos.rs:76`](../toolchain/nonos-std/sys/args/nonos.rs#L76 "HEADER")),
so a caller could set the `cwd=` and `env=` of a tool. Both tool start
paths take their words from
[`tool_words`](../src/userspace/tool_capsules/tool_argv.rs#L30 "tool_words"):
`spawn_with_args`, Caller and Kernel
([`spec.rs:114`](../src/userspace/tool_capsules/spec.rs#L114 "tool_words")),
and the model fetcher
([`model_fetch/spawn.rs:69`](../src/userspace/tool_capsules/model_fetch/spawn.rs#L69 "tool_words")),
which drops empty words as before and refuses the blob when the first word
left begins with byte 1 ([`tool_argv.rs:37`](../src/userspace/tool_capsules/tool_argv.rs#L37 "START_MARK")),
`SpawnError::StartHeader` ([`spawn_error.rs:55`](../src/kernel_core/process_spawn/capsule_spawn/spawn_error.rs#L55 "StartHeader")),
EINVAL
([`linux_terminal.rs:46`](../src/userspace/tool_capsules/linux_terminal.rs#L46 "ERRNO_INVAL"),
[`refusal.rs:39`](../src/userspace/tool_capsules/model_fetch/refusal.rs#L39 "ERRNO_INVAL")).
A raw first-byte test would pass `\0\x01...`. A tool so starts with no `cwd=`, takes its root by
the rule above, and has an empty environment: `CC_TEST_WORK` and
`RUSTC_TEST_WORK` name the run on the host alone.

**The runner makes the run. Not trust path.** One `mkdir` of its working
directory, mode 0700, no parents; the store answers EEXIST for a path
already there
([`mkdir.rs:28`](../userland/capsule_vfs/src/store/fdtable/mkdir.rs#L28 "Exists")).
The EEXIST pass of
[`runner.c:67`](../userland/nonos_llvm/cc/runner.c#L67 "EEXIST") and the
[`create_dir_all`](../userland/nonos_rustc/drive/runner.rs#L55 "create_dir_all")
of `runner.rs` go. On any error, EEXIST or the ENOENT of the gate
([`tool_tree.rs:86`](../userland/capsule_vfs/src/server/fs_gate/tool_tree.rs#L86 "root()")),
the runner prints `the run directory was not made` and the error, and exits
2 before any unpack, read or start; a root it could not learn leaves `/`,
whose create fails the same way. The pack goes under `<run>/tool/`.

## A3. Who removes `<tree>/<boot>.<n>` (condition 3)

- **The runner, at every end it reaches. Not trust path.** After `SUMMARY`,
  and before an exit 2 that follows the create, it removes `<run>` whole,
  by `nftw` with `FTW_DEPTH | FTW_PHYS` in C and `remove_dir_all` in Rust;
  `<run>` holds no tool tree, so the gate admits it
  ([`tool_tree.rs:78`](../userland/capsule_vfs/src/server/fs_gate/tool_tree.rs#L78 "holds_tool_tree")).
- **vfs, at the create of the next run. TRUST PATH.** It takes what a run
  ended by a signal left ([reclaim](0006-clang-lld-image-bound-plan-side-reclaim.md)).
- **The boot.** The store is in memory
  ([`seed.rs:32`](../userland/capsule_vfs/src/store/fdtable/seed.rs#L32 "/tmp")),
  but a tool owns its files
  ([`persist.rs:29`](../userland/capsule_vfs/src/store/fdtable/persist.rs#L29 "owner")),
  and `OP_STORE_PERSIST` passes the gate
  ([`scope.rs:55`](../userland/capsule_vfs/src/server/fs_gate/scope.rs#L55 "OP_STORE_PERSIST")).
  Taken, a later code item with its test: vfs refuses it for a path inside
  a tool tree, so a boot starts with both trees empty.

## Tests and reverts

- Each `host.sh` of `nonos_llvm` and `nonos_rustc`: a work directory that
  exists ends the run, exit 2, nothing unpacked; a finished run leaves no
  file; `resume` prints the usage line, exit 2, and writes no `at`.
- Built: `spawn_bound_proofs` `tests/tool_argv.rs`, the header, `\0` or
  `\0\0` then the header refused, a normal vector and an empty blob as
  before; `tests/tool_argv_glue.rs`, the words taken from `tool_words`.
- Built: fake `crt_root_tests.c` and `std_pal_proofs` `start_dir_tests.rs`:
  a rooted start with no `cwd=` starts in its root; a `cwd=` wins; with no
  IPC, no `MkFileRoot`; a failed answer changes nothing. A `cwd=` that
  wins and no `MkFileRoot` without IPC already hold on main, which never
  asks: those tests fail only under their reverts.
- The rest fail on main. Reverts caught: `create_dir_all`; no removal at the
  end; `resume` back; no IPC test; `tool_words` not called and a raw
  first-byte test (both run). The guest job is on the child page.
