# ADR 0006, plan: the tool side of a run, what is built and what waits

Part of the [plan](0006-clang-lld-image-bound-plan.md) of ADR 0006. Unit
7, with the [tree](0006-clang-lld-image-bound-plan-tree.md) page, which
holds the plan as accepted. This page says what the unit built, the
answers it waits for, and the tests and reverts of the part built. Built
is not booted: every answer below is a host test or a prediction.

## What is built

- The boot self-test of the tools leaves `entry.rs`, 209 lines, now 185,
  for its own file:
  [`TOOLS`](../src/userspace/init/tool_runs.rs#L32 "TOOLS") and the
  loop that runs them through
  [`run_embedded_for_kernel`](../src/userspace/init/tool_selftest.rs#L31 "run_embedded_for_kernel"),
  in `init/tool_selftest.rs` (the list and the loop now in `tool_runs.rs`),
  compiled only under `nonos-tool-selftest`
  ([`mod.rs:30`](../src/userspace/init/mod.rs#L30 "nonos-tool-selftest")).
  `entry.rs` keeps the one call in boot order
  ([`entry.rs:50`](../src/userspace/init/entry.rs#L50 "run_tool_selftest();")).
  The list and the order of the runs are as before: no booted answer
  changes.

## What waits, and why

Each item below rests on an answer the pages do not give. The unit stops
there, as the plan asks of a unit that meets one.

- **The exclusive create of the run.** Conditions 2 and 3 of the
  [conditions](0006-clang-lld-image-bound-plan-conditions.md) come before
  unit 7 and are not met. Every start of a tool gets a new root
  ([`run_root`](../src/security/local_build/tool_trees.rs#L107 "run_root")),
  so a run made by an exclusive create can never reopen the place file of
  the run before it: `cc-test resume` and `rustc-test resume`, which the
  steps type round after round, would start from step 0 each time.
  Whether `resume` goes, or where its place file lives, is condition 2;
  who reclaims `<tree>/<boot>.<n>` once the tool ends is condition 3.
  Built since: `resume` is gone and each runner makes its working
  directory by one exclusive create and removes it at its end
  ([`runner.c:68`](../userland/nonos_llvm/cc/runner.c#L68 "mkdir(run, 0700)"),
  [`runner.rs:48`](../userland/nonos_rustc/drive/runner.rs#L48 "DirBuilder")),
  as the [run](0006-clang-lld-image-bound-plan-side-run.md) page says.
- **The roots of the children and the tool form of the C library.** The
  tree page names the roots, `child/<k>` and the directory of a unit, and
  says the library starts a file with no certificate, in a tool, by the
  tool form. No page says how the runner hands that root to
  `posix_spawn` or to the `Command` of Rust std, nor how the library
  learns that its process is a tool. Until it does, the library makes no
  tool-form request, so the resend it must never make
  ([`spawn_form.c:114`](../userland/nonos_musl/overlay/src/nonos/spawn_form.c#L114 "EINVAL"))
  cannot occur, and the fake case and its `reverts.py` entry wait with it.
- **The entry `cc-test mark`.** cc-test is held native: no object of it
  traps by itself
  ([`userland/nonos_llvm/build.sh:89`](../userland/nonos_llvm/build.sh#L89 "cc-test is not native")),
  and the C library shows no NONOS call to a program
  ([`nonos.h:8`](../userland/nonos_musl/overlay/src/nonos/nonos.h#L8 "Nothing here is visible")).
  A raw tool-form request and a raw `MkLocalSign` from the runner need an
  entry of the library that no page names. An entry the runner reads as
  a usage error would prove nothing, so none is added.

## The self-test entry, once the library answers

Since unit 4b, a tool the kernel starts holds neither ProcessSpawn nor
LocalSign (row A9), and a call outside its declared word ends the whole
process with SIGSYS, status 159
([`src/syscall/contract/dispatch.rs:62`](../src/syscall/contract/dispatch.rs#L62 "end_if_undeclared")).
So a single run cannot print the answers of two calls: the first ends
it. The entry is then two runs, one probe each: `cc-test mark form`
makes one raw tool-form request, `cc-test mark sign` one `MkLocalSign`.
Each prints the name of its probe before the call and an answer line
after it. The step `selftest.mark` reads, for each run, the name, one
`[CAP-DENY] pid=` line, one `[CAP-KILL]` line and no answer line. A run
that prints an answer held the bit: a Caller start keeps both, and its
tool form gets EPERM from `tool.rs` and its `MkLocalSign` from the
handler, so the revert that starts the entry as Caller is caught by the
answer line.

## Tests and reverts of the part built

- `only_init_s_self_test_takes_the_kernel_run`
  ([`tool_glue.rs:43`](../userland/spawn_bound_proofs/src/tests/tool_glue.rs#L43 "only_init_s_self_test_takes_the_kernel_run")),
  in `spawn_bound_proofs`: the kernel run is called once, in
  `tool_selftest.rs`, with the service and argument vector of the list;
  `entry.rs` names it nowhere and calls the new file only under
  `nonos-tool-selftest`; the module is declared only under that feature.
- Reverts caught, each planted, the crate tested (one test fails) and the
  tree restored: a second kernel run left in `entry.rs`; the call of the
  self-test made with no feature; the module declared with no feature;
  the list run through `run_named` in place of the kernel run.

## Open

Conditions 2 and 3, the hand-over of a child root to the library, and a
library entry for a raw call: each needs a reviewed answer on these
pages before the rest of unit 7 is built. The tool form stays EPERM
until unit 8, which admits it on a development kernel.

The answers proposed for review are on the
[side run](0006-clang-lld-image-bound-plan-side-run.md) and
[side reclaim](0006-clang-lld-image-bound-plan-side-reclaim.md) pages
(conditions 2 and 3), the
[side child](0006-clang-lld-image-bound-plan-side-child.md) page (the child
roots, the review list) and the
[side probe](0006-clang-lld-image-bound-plan-side-probe.md) page (the
library entry).
