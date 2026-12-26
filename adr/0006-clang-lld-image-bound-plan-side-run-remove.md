# ADR 0006, plan: unit 7, the removal of the run, and the tests

Part of
[unit 7, the run of a tool and its end](0006-clang-lld-image-bound-plan-side-run.md)
in the plan of ADR 0006: who removes `<tree>/<boot>.<n>`, condition 3 of the
[conditions](0006-clang-lld-image-bound-plan-conditions.md), and the tests and
reverts of the unit.

## A3. Who removes `<tree>/<boot>.<n>` (condition 3)

- **The runner, at every end it reaches. Not trust path. Built.** After
  `SUMMARY`, pass or fail, and before an exit 2 that follows the create,
  it removes `<run>` whole
  ([`runner.c:91`](../userland/nonos_llvm/cc/runner.c#L91 "end_run"),
  [`runner.c:76`](../userland/nonos_llvm/cc/runner.c#L76 "end_run"),
  [`runner.rs:115`](../userland/nonos_rustc/drive/runner.rs#L115 "end_run"),
  [`runner.rs:84`](../userland/nonos_rustc/drive/runner.rs#L84 "end_run"),
  [`runner.rs:90`](../userland/nonos_rustc/drive/runner.rs#L90 "end_run")),
  by `cc_test_rm_tree` in C
  ([`tree.c:26`](../userland/nonos_llvm/cc/tree.c#L26 "cc_test_rm_tree")),
  depth first with no recursion, one directory open at a time and no link
  followed
  ([`tree.c:35`](../userland/nonos_llvm/cc/tree.c#L35 "lstat")), not
  `nftw`, which in musl descends no more levels than its descriptor limit
  and so leaves a deeper tree; by path in Rust
  ([`tree.rs:17`](../userland/nonos_rustc/drive/tree.rs#L17 "remove"));
  a removal that fails prints `the run directory was not removed` and exits
  2. ENOENT of an entry below `<run>`, never of `<run>` itself, is that
  entry gone ([links units](0006-clang-lld-image-bound-links-units.md#k2-built), K2). `<run>` holds no tool tree, so the gate admits it
  ([`tool_tree.rs:78`](../userland/capsule_vfs/src/server/fs_gate/tool_tree.rs#L78 "holds_tool_tree")).
- **vfs, at the create of the next run. TRUST PATH.** It takes what a run
  ended by a signal left ([reclaim](0006-clang-lld-image-bound-plan-side-reclaim.md)).
- **The boot.** The store is in memory
  ([`seed.rs:32`](../userland/capsule_vfs/src/store/fdtable/seed.rs#L32 "/tmp")),
  but a tool owns its files
  ([`userland/capsule_vfs/src/store/fdtable/persist.rs:33`](../userland/capsule_vfs/src/store/fdtable/persist.rs#L33 "owner")),
  and `OP_STORE_PERSIST` passes the gate
  ([`scope.rs:55`](../userland/capsule_vfs/src/server/fs_gate/scope.rs#L55 "OP_STORE_PERSIST")).
  Built: EACCES inside a tool tree ([`store_persist.rs:49`](../userland/capsule_vfs/src/server/handlers/store_persist.rs#L49 "tool_tree_of")),
  so no new run reaches the disk; older records still load ([reclaim](0006-clang-lld-image-bound-plan-side-reclaim-built.md), Open).

## Tests and reverts

- Built, on the build machine: the runner of each tool with two steps of
  its own and a pack of one file
  ([`nonos_llvm/runner_build.py`](../tools/nonos_llvm/runner_build.py#L77 "Harness"),
  [`nonos_rustc/runner_build.py`](../tools/nonos_rustc/runner_build.py#L64 "Harness"),
  `runner.rs` and `counts.rs` mounted by path).
  [`nonos_llvm/test_runner.py`](../tools/nonos_llvm/test_runner.py#L19 "Runner")
  (seven tests) and
  [`nonos_rustc/test_runner.py`](../tools/nonos_rustc/test_runner.py#L19 "Runner")
  (six tests): a run made 0700 and removed at its end, a failed run
  removed too, a run directory already there (with an `at` in it) ends
  the run, exit 2, nothing unpacked, the working directory taken as the
  run with no variable, no parents made, `resume` and every other word a
  usage error that makes nothing, `N` a fresh run from step N.
  [`tools/nonos_llvm/test_runner_ends.py:19`](../tools/nonos_llvm/test_runner_ends.py#L19 "Ends")
  (four tests) and
  [`tools/nonos_rustc/test_runner_ends.py:19`](../tools/nonos_rustc/test_runner_ends.py#L19 "Ends")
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
  `cc_test_rm_tree` removes it (a prediction for NONOS, where musl is the C
  library); no IPC test; `tool_words` not called and a raw first-byte test
  (both run). The guest job is on the child page.
