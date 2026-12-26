# ADR 0006, plan: the start a tool makes

Part of the [plan](0006-clang-lld-image-bound-plan.md) of ADR 0006. Unit 8
is built ([route, built](0006-clang-lld-image-bound-plan-route-built.md)). Unit 8, trust path. Unit 9, the store route,
is on its own [page](0006-clang-lld-image-bound-plan-store.md).

## Unit 8: the tool form admitted

Once `admits` passes (unit 2), the tool form of the
[start](0006-clang-lld-image-bound-start.md) page runs in place of
[`refused`](../src/syscall/microkernel/proc_spawn/tool.rs#L83 "refused"), now [`start`](../src/syscall/microkernel/proc_spawn/tool.rs#L44 "start"),
in this order:

1. in the order of step 2 of the tool form on the start page: the live
   children of the tool, a fifth EAGAIN (unit 3); the asked caps within
   [`LOCAL_CEILING`](../src/security/local_build/rules_admit.rs#L39 "LOCAL_CEILING")
   and the caller, else EPERM; the asked root, normalized before the
   test, strictly below `<run>/child/` of the caller, else EINVAL. The
   same step holds every form that roots a child, the named-image form of
   the [Go](0006-clang-lld-image-bound-go.md) port included. `admits` (unit 2) has
   already held the caller to ProcessSpawn and LocalSign;
2. the hold and the copy, as the local form makes them
   ([`local.rs:57`](../src/syscall/microkernel/proc_spawn/local.rs#L57 "read_blob")),
   so a child image stays held to `ELF_MAX`;
3. one measurement of the kernel copy;
4. the enrolled local root names `Authority::Developer`, the test of
   [`src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/local_proof.rs:58`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/local_proof.rs#L58 "authority_for"),
   else EACCES; the caps of
   [`local_admit`](../src/security/local_build/rules_admit.rs#L64 "local_admit")
   over the asked caps with the console grants added, as
   [`local_child.rs:56`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/local_child.rs#L56 "dev_grants")
   adds them; no `sign` and no `verify`;
5. `[TOOL-START] tool=T pid=P measurement=M caps=C root=R`, the root last so a space or `=` in it forges no field, `M` as
   [`src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/local_proof.rs:85`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/local_proof.rs#L85 "label")
   gives it, then the start, marked a local build with its root.

The child is a local build: rooted, held to
[`LOCAL_PEERS`](../src/services/registry/peers.rs#L36 "LOCAL_PEERS"),
with no namespace, so `tool_namespace` false (unit 4b) and every start
of its own refused by `admits`.

- Files: `proc_spawn/tool.rs`, `tool_admit.rs` (new, step 1),
  `from_vfs/load/tool_child.rs` (new, steps 3 to 5), `local_proof.rs`
  (`authority_for` visible to `tool_child.rs`), `proc_spawn/errno.rs`,
  and `userland/nonos_llvm/test/cc-test.steps` with its expected file.
- Tests that fail on main:
  - `kernel_proofs/src/process/local_build/tool_form_tests.rs`, glue: no
    `sign`, no `verify`, no `copy_to_user` on the path; step 1 before
    `hold`; the line before the start; a request with a fifth child, a
    cap past the ceiling and a bad root gets EAGAIN, then with four
    children EPERM, then with good caps EINVAL; the console grants in the
    admitted caps;
  - step 1 with a root of `<run>`, `<run>/child`, `<run>/child/.` and
    `<run>/child/k/..`: each EINVAL, the root normalized before the test;
  - the steps of `userland/nonos_llvm/test/cc-test.steps`, each booted,
    a guest job:
    - `run.line`, `run.root`, `run.routes`, as the routes page records:
      `run.routes` makes the six routes raw, each EPERM with one line,
      then `MkDataRead` from the tool, EPERM, then a second thread of the
      tool calls `MkLocalSign`: a tool that holds LocalSign (a Caller
      start keeps it) gets EPERM from the handler refusal
      ([`local_sign.rs:28`](../src/syscall/microkernel/local_sign.rs#L28 "refused")) and no line; one
      without the bit is ended with SIGSYS, status 159
      ([`src/syscall/contract/dispatch.rs:62`](../src/syscall/contract/dispatch.rs#L62 "end_if_undeclared")),
      after one `[CAP-DENY] pid=` line and one `[CAP-KILL]` line;
    - `run.preplant`: a dev-sealed cc-test started by the signed form from
      the Terminal is EPERM; a FileSystem program gets ENOENT on mkdir and
      on list of `/tmp/cc`; a run whose directory already exists ends with
      no `[TOOL-START]` line; the next `MkToolRun` registers its endpoint;
    - `run.plant`: an unrelated FileSystem program writes under `/tmp/cc`
      during a run and gets ENOENT; the planted ELF never starts, and no
      `[TOOL-START]` line names its measurement;
    - `run.child`: a child that writes into `<run>/tool/` gets ENOENT; a
      fifth live child is EAGAIN, and an unrelated program still verifies
      a capsule.
- Reverts caught, each built (route built page): the root test as `starts_with` without the separator;
  the root test as `inside_root`, which takes `<run>/child` and `<run>`
  ([reclaim](0006-clang-lld-image-bound-plan-side-reclaim.md) rests on it);
  the root tested before the limits; the console grants left out;
  `sign` called; the line after the start; the admission without the
  authority check.
- Review: whether the copy of step 2 can differ from the bytes measured
  in step 3 (it cannot if both read the one kernel copy); whether the
  local root of a machine with none enrolled fails closed.

GUEST JOB: on a development image with `nonos-capsule-cc-test`, after
units 1 to 8: the dev Terminal runs `cc-test`; expected one
`[TOOL-START]` line per child naming its root, then the steps of
`cc-test.steps` as the routes and root pages record.
