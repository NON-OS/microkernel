# ADR 0006, plan: unit 7, `resume` dropped

Part of
[unit 7, the run of a tool and its end](0006-clang-lld-image-bound-plan-side-run.md)
in the plan of ADR 0006: why the runner drops `resume`, condition 2 of the
[conditions](0006-clang-lld-image-bound-plan-conditions.md).

## A1. `resume` is dropped (condition 2). Not trust path. Built

Every start of a tool gets a fresh root: the boot word, drawn once
([`tool_finish.rs:35`](../src/kernel_core/process_spawn/capsule_spawn/runner/install/tool_finish.rs#L35 "BOOT")),
and a count that only grows
([`src/kernel_core/process_spawn/capsule_spawn/runner/install/tool_finish.rs:54`](../src/kernel_core/process_spawn/capsule_spawn/runner/install/tool_finish.rs#L54 "fetch_add")).
A resume reads a place file an earlier process wrote, which a fresh root
exists to forbid.

- **Not taken: a resume the kernel admits**: a new word on
  [`sys_tool_run`](../src/syscall/microkernel/tool_run.rs#L48 "sys_tool_run"),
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
