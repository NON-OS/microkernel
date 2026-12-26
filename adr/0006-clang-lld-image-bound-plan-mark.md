# ADR 0006, plan: the predicates, the tool trees and the peer list

Part of the [plan](0006-clang-lld-image-bound-plan.md) of ADR 0006. Design
only; nothing here is built. Unit 1, trust path.

## Unit 1: the record of a start, the kernel tool trees, the data volume (T2)

`file_root` answers `None` for a missing, zombie or terminated pid
([`local_build.rs:43`](../src/process/core/local_build.rs#L43 "file_root")).
The process control block was 268 lines and may only shrink, so the two
fields of a local build leave it for one field
([`src/process/core/pcb.rs:121`](../src/process/core/pcb.rs#L121 "hold")), a
[`LocalHold`](../src/process/core/pcb_hold.rs#L34 "LocalHold") in a new
`pcb_hold.rs`. Every later field lands with its writer and its reader in
one commit: `tool` and `started_by` (Caller or Kernel) with unit 3,
`sign_holder` with unit 4a, `tool_namespace` with unit 4b. Every field is
set once before the pid is queued and never cleared.
[`inherit`](../src/process/core/local_build.rs#L65 "inherit") copies every
field of `LocalHold` to a thread save `sign_holder`: a `HeldSign` is
neither `Clone` nor `Copy` (unit 4a), so a thread holds none. The pure
reader `rooted_by` lives in `pcb_hold.rs`, so a proof crate mounts it.

**The process, not the thread (condition 1).** A thread has a pid and a
record of its own, which carries no holder. So each rule that asks about
the caller asks about its process,
[`current_process_id`](../src/process/core/api.rs#L83 "current_process_id"),
never `current_pid`: `start_rule::admits` wherever its subject is the
caller (unit 2), `tool_parent::holds` in `run_named` and `check` of the
signed form (unit 3), each with a glue test and a revert on the
[rule](0006-clang-lld-image-bound-plan-rule.md) and
[run](0006-clang-lld-image-bound-plan-run.md) pages. A window thread of
the Terminal is then held as the Terminal, a thread of a tool as the tool.

- `rooted(pid)` is `file_root(pid) != Some(None)`, in a new
  `tool_mark.rs`, where unit 3 adds `tool(pid)` and `started_by(pid)`.
- The three data calls refuse, EPERM, `current_is_local_build() ||
  rooted(current)`
  ([`read.rs:42`](../src/syscall/microkernel/data/read.rs#L42 "current_is_local_build"),
  [`import_read.rs:38`](../src/syscall/microkernel/data/import_read.rs#L38 "current_is_local_build"),
  [`stat.rs:27`](../src/syscall/microkernel/data/stat.rs#L27 "current_is_local_build")).
  Today every rooted process is a local build
  ([`local_finish.rs:59`](../src/kernel_core/process_spawn/capsule_spawn/runner/install/local_finish.rs#L59 "mark_local_build")),
  so one answer alone changes: a caller whose own record has ended, which
  `rooted` reads as rooted, gets EPERM.

**The kernel tool trees.** A new `tool_trees.rs` under
`src/security/local_build/`, with no feature, holds `TOOL_TREES`: for
cc-test the namespace `systems.nonos.tool.cc-test`, the tree `/tmp/cc`, the service name
`tool.cc-test` and the reply name `endpoint.tool.cc-test.reply`
([`Capsule.mk:22`](../userland/capsule_cc_test/Capsule.mk#L22 "CAPSULE_NAMESPACE"));
for rustc-test the same four of its own
([`Capsule.mk:22`](../userland/capsule_rustc_test/Capsule.mk#L22 "CAPSULE_NAMESPACE")).
`tree_of(namespace)` is pure and the peer rule reads it; unit 3 adds
`tree_of_name(name)`, which it reads first.

**The signed peer list of a tool program.** cc-test and rustc-test reach
only `vfs_pool` today because their signed manifests say so
([`userland/capsule_cc_test/Capsule.mk:43`](../userland/capsule_cc_test/Capsule.mk#L43 "CAPSULE_IPC_PEERS"),
[`userland/capsule_rustc_test/Capsule.mk:43`](../userland/capsule_rustc_test/Capsule.mk#L43 "CAPSULE_IPC_PEERS")),
and the verified spawn installs that list
([`preflight.rs:76`](../src/kernel_core/process_spawn/capsule_spawn/runner/preflight.rs#L76 "peers_gate")).
On a `nonos-dev-attest` kernel a manifest with no list passes
([`peers_gate.rs:41`](../src/kernel_core/process_spawn/capsule_spawn/runner/peers_gate.rs#L41 "listless_admitted")),
and that is the kernel the tools run on. So a new pure
`tool_peers::admitted(tree, list)` in `src/security/local_build/` holds a
manifest whose namespace has a tool tree to a signed list equal to
[`LOCAL_PEERS`](../src/services/registry/peers.rs#L36 "LOCAL_PEERS"),
`vfs_pool` alone: no list, an empty list, or any other name is
`SpawnError::NoPeerList` with one `[CAP-DENY] tool peers` line. It must
come before the return of a signed list
([`peers_gate.rs:40`](../src/kernel_core/process_spawn/capsule_spawn/runner/peers_gate.rs#L40 "ipc_peers"))
as well as before `listless_admitted`: placed between the two it would
run for listless manifests alone and let a signed `vfs_pool installer`
through. So the whole order moves into a pure
`tool_peers::decide(tree, list, listless)`, answering signed, open or
refused, with `admitted` its tool clause; `peers` calls it first and
only maps its answer to the return and the log line. With no feature it
binds every verified spawn: the signed form, `MkCapsuleLoad` through the
installer, the registry entry, the store manifests of unit 9. A copy
takes the list recorded for its program
([`copy_child.rs:81`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/copy_child.rs#L81 "ipc_peers")),
which this check already passed. With that list a tool program cannot
send to the installer, so it cannot ask a `MkCapsuleLoad` in its own
name; unit 2 refuses that load to a rooted parent as well.

- Files: `src/process/core/pcb.rs`, `pcb_hold.rs` (new), `local_build.rs`,
  `tool_mark.rs` (new), `table/build_pcb.rs`, the `mod.rs` of
  `src/process/core` and of `src/process`, the three data calls,
  `tool_trees.rs` and `tool_peers.rs` (new) and the `mod.rs` of
  `src/security/local_build/`, `runner/peers_gate.rs`,
  `src/services/registry.rs` (it names `LOCAL_PEERS` to the rule),
  `schema/peer.rs` (a `PeerName` reads as text), `check_tool_peers.py`
  (new, under `scripts/`), the CI list that runs it, and the proofs.
- Tests that fail on main, each in `userland/kernel_proofs/src/process/local_build/`:
  - `tool_mark_tests.rs`: `rooted` true for `None` and `Some(Some)`, false
    for `Some(None)` alone, read off a live record;
  - `start_glue_tests.rs`, its data part: the rooted check present in each
    of the three files, before any read; `inherit` copies every field of
    `LocalHold`, read off its struct, save `sign_holder`, which it names
    nowhere; a thread record equals that of its process;
  - `tool_tree_tests.rs`: each entry equal to the namespace, service and
    reply name of its `Capsule.mk`, read by `include_str!`;
  - `tool_peer_tests.rs` (Kani): for a tool namespace, only
    `Some(["vfs_pool"])` passes, whatever `listless_admitted` answers;
    no list, an empty list, `vfs_pool` with one more name, and one other
    name each fail; a namespace with no tree is as today; each case run
    through `decide`, so a signed `vfs_pool installer` with `listless`
    true is refused. Its glue part: `decide` is the first statement of
    `peers`, which holds no other test of `ipc_peers` or
    `listless_admitted` and no `return` before it. `process` compiles for
    tests alone, so the Kani harnesses sit beside the mount of the two
    rules, in `kernel_proofs/src/security/local_build_tools/harness.rs`.
- `check_tool_peers.py` fails a `Capsule.mk` of a namespace `TOOL_TREES`
  names unless it sets `CAPSULE_IPC_PEERS := vfs_pool`; a planted
  `Capsule.mk` with no list is its self-test.
- Reverts caught: `rooted` as `matches!(.., Some(Some(_)))`; one data call
  with the local check alone; `inherit` leaving `file_root` out, and from
  unit 4a `inherit` copying `sign_holder`; the peer rule placed after the
  `listless_admitted` return; the rule applied to listless manifests
  alone, the signed list returned first in `decide` or in `peers`; a list
  holding `vfs_pool` and one more name admitted; an entry of `TOOL_TREES`
  naming another service than its `Capsule.mk`.
- Review: is a pid with no record held stricter everywhere `rooted` is
  read; does moving the fields change the order of any lock taken with
  the record; is `vfs_pool` the one peer a tool needs on every route.
