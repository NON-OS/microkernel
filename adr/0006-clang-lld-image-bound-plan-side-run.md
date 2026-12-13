# ADR 0006, plan: unit 7, the run of a tool and its end

Part of the [plan](0006-clang-lld-image-bound-plan.md) of ADR 0006. Design
only, nothing built: conditions 2 and 3 of the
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

**The library learns the root. Not trust path.** A tool start gives an
argument vector and no start header
([`spec.rs:114`](../src/userspace/tool_capsules/spec.rs#L114 "split")),
so the runner has no working directory to learn its root from. The C
library ([`crt1.c:81`](../userland/nonos_musl/overlay/crt/crt1.c#L81 "cwd="))
and the Rust std PAL
([`nonos.rs:59`](../toolchain/nonos-std/sys/args/nonos.rs#L59 "cwd="))
gain one start rule: when the header names no `cwd=` and `MkCapCheck` says
the process holds IPC, ask `MkFileRoot` of the own pid
([`file_root.rs:37`](../src/syscall/microkernel/process/file_root.rs#L37 "sys_file_root"),
IPC by [`syscalls.toml:806`](../abi/syscalls.toml#L806 "desc.MFRT")), and
take a root it answers as the working directory. No root, or any error,
leaves `/`, as today. It is the answer vfs already asks for each request
([`root_ask.rs:67`](../userland/capsule_vfs/src/server/fs_gate/root_ask.rs#L67 "mk_file_root")).

**A tool start refuses a start header. TRUST PATH.** The blob of the
caller is the whole argument vector, and both libraries read a first word
equal to the header as one
([`crt1.c:77`](../userland/nonos_musl/overlay/crt/crt1.c#L77 "HEADER"),
[`nonos.rs:56`](../toolchain/nonos-std/sys/args/nonos.rs#L56 "HEADER")),
so a caller could set the `cwd=` and `env=` of a tool. In
[`spawn`](../src/userspace/tool_capsules/run.rs#L102 "fn spawn") of
`run.rs`, the one path of both the Caller and the Kernel start, a blob
whose first byte is 1 is EINVAL before any spawn, by a pure
`header_free(argv)` in a new `tool_capsules/tool_argv.rs`. A tool so
starts with no `cwd=`, takes its root by the rule above, and has an empty
environment: `CC_TEST_WORK` and `RUSTC_TEST_WORK` name the run on the host
alone.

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
- **The boot.** The store is in memory: a boot starts with both trees
  empty ([`seed.rs:32`](../userland/capsule_vfs/src/store/fdtable/seed.rs#L32 "/tmp")).

## Tests, reverts and the guest job

- Each `host.sh` of `nonos_llvm` and `nonos_rustc`: a work directory that
  exists ends the run, exit 2, nothing unpacked; a finished run leaves no
  file; `resume` prints the usage line, exit 2, and writes no `at`.
- `tool_argv_tests.rs` in `spawn_bound_proofs`: a blob with the header, or
  a first byte 1 alone, is refused; `cc-test\0mark\0form` is taken; a glue
  test that `spawn` calls `header_free` before `spawn_with_args`.
- Fake `crt_tests.c` and `std_pal_proofs`: a rooted start with no `cwd=`
  starts in its root; a `cwd=` wins; with no IPC, no `MkFileRoot`.
- All fail on main. Reverts caught: `create_dir_all`; no removal at the
  end; `resume` back; no IPC test; `header_free` not called.
- GUEST JOB of unit 8, a development image with `nonos-capsule-cc-test`
  and `nonos-capsule-rustc-test` after units 1 to 8, both steps files as
  rewritten: the Terminal runs `cc-test` twice and `rustc-test` twice;
  expected each run one `SUMMARY` line, crash count 0, the same counts in
  both runs of a tool, no `the run directory was not made` line. Then
  `cc-test`, stopped by Ctrl-C after its first `RUN` line (SIGINT,
  [`interrupt.rs:42`](../userland/capsule_terminal/src/event/interrupt.rs#L42 "SIGINT")), and `cc-test`
  again: one `[VFS] run reclaim /tmp/cc 1` line before the first `RUN`
  line of that run, and none after a run that ended by `SUMMARY`. Then
  `cc-test resume` and `rustc-test resume` each print the usage line.
