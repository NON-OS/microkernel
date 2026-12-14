# ADR 0006, plan: unit 7, the run of a tool and its end

Part of the [plan](0006-clang-lld-image-bound-plan.md) of ADR 0006. Design;
built: the start header refusal of A2, and the runner items of A1, A2 and
A3 (the resume dropped, the exclusive create, the removal at the end): conditions 2 and 3 of the
[conditions](0006-clang-lld-image-bound-plan-conditions.md), left open on
the [side](0006-clang-lld-image-bound-plan-side.md) page. The vfs removal
is on the [reclaim](0006-clang-lld-image-bound-plan-side-reclaim.md) page,
the rest on the [child](0006-clang-lld-image-bound-plan-side-child.md) page.

## A1. `resume` is dropped (condition 2). Not trust path. Built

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
  `resume`, or any other word, is a usage error, exit 2, before the run is
  made
  ([`runner.c:95`](../userland/nonos_llvm/cc/runner.c#L95 "usage"),
  [`runner.rs:36`](../userland/nonos_rustc/drive/runner.rs#L36 "usage")).
  The place file `at`, its writer and its reader are gone, and with them
  the `CRASH` line, whose only source they were; `SUMMARY` keeps its form,
  its crash count a literal 0
  ([`runner.c:122`](../userland/nonos_llvm/cc/runner.c#L122 "crash 0"),
  [`runner.rs:109`](../userland/nonos_rustc/drive/runner.rs#L109 "crash 0")).
  `place.rs` keeps `Counts` alone, renamed
  [`counts.rs`](../userland/nonos_rustc/drive/counts.rs#L9 "Counts"),
  with no crash field.
- **The steps files are files of unit 7.**
  [`cc-test.steps`](../userland/nonos_llvm/test/cc-test.steps#L66 "type:cc-test")
  and
  [`rustc-test.steps`](../userland/nonos_rustc/test/rustc-test.steps#L68 "type:rustc-test")
  lost every round of `resume` with its `libctest1` and Ctrl-C: one
  `type:cc-test` with `wait:900`, one `type:rustc-test` with `wait:1800`,
  then the `until:SUMMARY total` each already ends with. The comparison
  takes both as runners that never resume
  ([`suites.py:64`](../tools/nonos_libc_compare/suites.py#L64 "fresh")):
  a later boot is one round from step N
  ([`rounds.py:69`](../tools/nonos_libc_compare/rounds.py#L69 "fresh")).

Why a restart is acceptable: a step that ends the process ends the run with
no `SUMMARY` line, so the steps file fails at `until:SUMMARY total`, and
serial.log holds the `RUN` line of the step and the line that ended it. A
crash is a failure to fix first, so later counts, which resume gave,
decide no verdict.

## A2. The exclusive create of the run

**The library learns the root. Not trust path. Built.** A tool start gives an
argument vector and no start header
([`spec.rs:116`](../src/userspace/tool_capsules/spec.rs#L116 "tool_words")),
so the runner has no working directory to learn its root from. The C
library ([`crt1.c:83`](../userland/nonos_musl/overlay/crt/crt1.c#L83 "cwd="))
and the Rust std PAL
([`nonos.rs:80`](../toolchain/nonos-std/sys/args/nonos.rs#L80 "cwd="))
gain one start rule: when the header names no `cwd=` and `MkCapCheck` says
the process holds IPC, ask `MkFileRoot` of the own pid
([`file_root.rs:37`](../src/syscall/microkernel/process/file_root.rs#L37 "sys_file_root"),
IPC by [`abi/syscalls.toml:816`](../abi/syscalls.toml#L816 "desc.MFRT")), and
take a root it answers as the working directory. No root, or any error,
leaves `/`, as today. It is the answer vfs already asks for each request
([`root_ask.rs:77`](../userland/capsule_vfs/src/server/fs_gate/root_ask.rs#L77 "mk_file_root")).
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
([`spec.rs:116`](../src/userspace/tool_capsules/spec.rs#L116 "tool_words")),
and the model fetcher
([`model_fetch/spawn.rs:69`](../src/userspace/tool_capsules/model_fetch/spawn.rs#L69 "tool_words")),
which drops empty words as before and refuses the blob when the first word
left begins with byte 1 ([`tool_argv.rs:37`](../src/userspace/tool_capsules/tool_argv.rs#L37 "START_MARK")),
`SpawnError::StartHeader` ([`spawn_error.rs:56`](../src/kernel_core/process_spawn/capsule_spawn/spawn_error.rs#L56 "StartHeader")),
EINVAL
([`linux_terminal.rs:46`](../src/userspace/tool_capsules/linux_terminal.rs#L46 "ERRNO_INVAL"),
[`refusal.rs:39`](../src/userspace/tool_capsules/model_fetch/refusal.rs#L39 "ERRNO_INVAL")).
A raw first-byte test would pass `\0\x01...`. A tool so starts with no `cwd=`, takes its root by
the rule above, and has an empty environment: `CC_TEST_WORK` and
`RUSTC_TEST_WORK` name the run on the host alone.

**The runner makes the run. Not trust path. Built.** One `mkdir` of its
working directory, mode 0700, no parents; the store answers EEXIST for a
path already there
([`mkdir.rs:28`](../userland/capsule_vfs/src/store/fdtable/mkdir.rs#L28 "Exists")).
In C, [`runner.c:101`](../userland/nonos_llvm/cc/runner.c#L101 "mkdir(run, 0700)")
on the path of
[`run_path`](../userland/nonos_llvm/cc/runner.c#L75 "run_path"): the
working directory, or `CC_TEST_WORK` on the build machine
([`runner.c:77`](../userland/nonos_llvm/cc/runner.c#L77 "CC_TEST_WORK")).
In Rust, [`runner.rs:48`](../userland/nonos_rustc/drive/runner.rs#L48 "DirBuilder")
on the working directory
([`runner.rs:45`](../userland/nonos_rustc/drive/runner.rs#L45 "current_dir"))
or `RUSTC_TEST_WORK`. The EEXIST pass of the C runner and the
`create_dir_all` of `runner.rs` are gone, and `out` is made the same way
([`runner.c:107`](../userland/nonos_llvm/cc/runner.c#L107 "mkdir"),
[`runner.rs:81`](../userland/nonos_rustc/drive/runner.rs#L81 "create_dir")).
On any error, EEXIST or the ENOENT of the gate
([`tool_tree.rs:86`](../userland/capsule_vfs/src/server/fs_gate/tool_tree.rs#L86 "root()")),
the runner prints `the run directory was not made` and the error
([`runner.c:102`](../userland/nonos_llvm/cc/runner.c#L102 "was not made"),
[`runner.rs:72`](../userland/nonos_rustc/drive/runner.rs#L72 "was not made")),
and exits 2 before any unpack, read or start; a root it could not learn
leaves `/`, whose create fails the same way. The pack goes under
`<run>/tool/`
([`runner.c:105`](../userland/nonos_llvm/cc/runner.c#L105 "/tool"),
[`runner.rs:76`](../userland/nonos_rustc/drive/runner.rs#L76 "tool")).

## A3. Who removes `<tree>/<boot>.<n>` (condition 3)

- **The runner, at every end it reaches. Not trust path. Built.** After
  `SUMMARY`, pass or fail, and before an exit 2 that follows the create,
  it removes `<run>` whole
  ([`runner.c:124`](../userland/nonos_llvm/cc/runner.c#L124 "end_run"),
  [`runner.c:109`](../userland/nonos_llvm/cc/runner.c#L109 "end_run"),
  [`runner.rs:115`](../userland/nonos_rustc/drive/runner.rs#L115 "end_run"),
  [`runner.rs:84`](../userland/nonos_rustc/drive/runner.rs#L84 "end_run"),
  [`runner.rs:90`](../userland/nonos_rustc/drive/runner.rs#L90 "end_run")),
  by `rm_tree` in C
  ([`runner.c:37`](../userland/nonos_llvm/cc/runner.c#L37 "rm_tree")),
  depth first with no recursion, one directory open at a time and no link
  followed
  ([`runner.c:45`](../userland/nonos_llvm/cc/runner.c#L45 "lstat")), not
  `nftw`, which in musl descends no more levels than its descriptor limit
  and so leaves a deeper tree; by `remove_dir_all` in Rust
  ([`runner.rs:54`](../userland/nonos_rustc/drive/runner.rs#L54 "remove_dir_all"));
  a removal that fails prints `the run directory was not removed` and exits
  2. `<run>` holds no tool tree, so the gate admits it
  ([`tool_tree.rs:78`](../userland/capsule_vfs/src/server/fs_gate/tool_tree.rs#L78 "holds_tool_tree")).
- **vfs, at the create of the next run. TRUST PATH.** It takes what a run
  ended by a signal left ([reclaim](0006-clang-lld-image-bound-plan-side-reclaim.md)).
- **The boot.** The store is in memory
  ([`seed.rs:32`](../userland/capsule_vfs/src/store/fdtable/seed.rs#L32 "/tmp")),
  but a tool owns its files
  ([`persist.rs:29`](../userland/capsule_vfs/src/store/fdtable/persist.rs#L29 "owner")),
  and `OP_STORE_PERSIST` passes the gate
  ([`scope.rs:55`](../userland/capsule_vfs/src/server/fs_gate/scope.rs#L55 "OP_STORE_PERSIST")).
  Built: EACCES inside a tool tree ([`store_persist.rs:49`](../userland/capsule_vfs/src/server/handlers/store_persist.rs#L49 "tool_tree_of")),
  so no new run reaches the disk; older records still load ([reclaim](0006-clang-lld-image-bound-plan-side-reclaim-built.md), Open).

## Tests and reverts

- Built, on the build machine: the runner of each tool with two steps of
  its own and a pack of one file
  ([`nonos_llvm/runner_build.py`](../tools/nonos_llvm/runner_build.py#L77 "Harness"),
  [`nonos_rustc/runner_build.py`](../tools/nonos_rustc/runner_build.py#L62 "Harness"),
  `runner.rs` and `counts.rs` mounted by path).
  [`nonos_llvm/test_runner.py`](../tools/nonos_llvm/test_runner.py#L19 "Runner")
  (seven tests) and
  [`nonos_rustc/test_runner.py`](../tools/nonos_rustc/test_runner.py#L19 "Runner")
  (six tests): a run made 0700 and removed at its end, a failed run
  removed too, a run directory already there (with an `at` in it) ends
  the run, exit 2, nothing unpacked, the working directory taken as the
  run with no variable, no parents made, `resume` and every other word a
  usage error that makes nothing, `N` a fresh run from step N.
  [`nonos_llvm/test_runner_ends.py`](../tools/nonos_llvm/test_runner_ends.py#L18 "Ends")
  (four tests) and
  [`nonos_rustc/test_runner_ends.py`](../tools/nonos_rustc/test_runner_ends.py#L18 "Ends")
  (four tests): a pack that does not unpack (C, Rust) and a `Config` that
  fails (Rust) remove the run and exit 2; a run moved away during a step
  is not removed, exit 2 with the reason; a link out of the run is never
  followed; in C, a run 40 levels deep is removed. Each `host.sh` keeps
  its run as `OUT/run` and no longer clears it, so one left there ends the
  run, exit 2, nothing written.
- Built: `spawn_bound_proofs` `tests/tool_argv.rs`, the header, `\0` or
  `\0\0` then the header refused, a normal vector and an empty blob as
  before; `tests/tool_argv_glue.rs`, the words taken from `tool_words`.
- Built: fake `crt_root_tests.c` and `std_pal_proofs` `start_dir_tests.rs`:
  a rooted start with no `cwd=` starts in its root; a `cwd=` wins; with no
  IPC, no `MkFileRoot`; a failed answer changes nothing. A `cwd=` that
  wins and no `MkFileRoot` without IPC already hold on main, which never
  asks: those tests fail only under their reverts.
- The rest fail on main. Reverts caught, each runner test run, fourteen
  planted and fourteen caught: `create_dir_all`, in C the EEXIST pass back
  and in Rust a recursive create; mode 0755; no removal at the end;
  `resume` back; an unpack failure that exits 2 with no removal; a failed
  removal that keeps the exit code; each in both; a Config failure with no
  removal in Rust; `stat` for `lstat` in C, which follows the link. The
  `nftw` of musl, compiled on the build machine in place of the C
  library one, leaves the 40 level run with `Directory not empty`;
  `rm_tree` removes it (a prediction for NONOS, where musl is the C
  library); no IPC test; `tool_words` not called and a raw first-byte test
  (both run). The guest job is on the child page.
