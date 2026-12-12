# ADR 0006, plan: the predicates, the tool trees and the peer list

Part of the [plan](0006-clang-lld-image-bound-plan.md) of ADR 0006. Design
only; nothing here is built. Unit 1, trust path.

## Unit 1: the record of a start, the kernel tool trees, the data volume (T2)

`file_root` answers `None` for a missing, zombie or terminated pid
([`local_build.rs:43`](../src/process/core/local_build.rs#L43 "file_root")).
The process control block is 268 lines and may only shrink, so the two
fields of a local build leave it
([`pcb.rs:127`](../src/process/core/pcb.rs#L127 "local_build"),
[`pcb.rs:134`](../src/process/core/pcb.rs#L134 "file_root")) for one
`LocalHold` in a new `pcb_hold.rs`, which also carries `tool` and
`started_by` (Caller or Kernel). Unit 3 is their one writer; unit 4a adds
`sign_holder` and unit 4b `tool_namespace`, each with its writer and its
reader in the same commit. Every field is set once before the pid is
queued and never cleared.
[`inherit`](../src/process/core/local_build.rs#L65 "inherit") copies the
whole `LocalHold` to a thread.

- `rooted(pid)` is `file_root(pid) != Some(None)`; `tool(pid)` and
  `started_by(pid)` read false and `None` for a missing, zombie or
  terminated record. Both live in a new `tool_mark.rs`.
- The three data calls refuse, EPERM, `current_is_local_build() ||
  rooted(current)`
  ([`read.rs:42`](../src/syscall/microkernel/data/read.rs#L42 "current_is_local_build"),
  [`import_read.rs:38`](../src/syscall/microkernel/data/import_read.rs#L38 "current_is_local_build"),
  [`stat.rs:27`](../src/syscall/microkernel/data/stat.rs#L27 "current_is_local_build")).
  Today every rooted process is a local build
  ([`local_finish.rs:48`](../src/kernel_core/process_spawn/capsule_spawn/runner/install/local_finish.rs#L48 "mark_local_build")),
  so nothing that runs today changes answer.

**The kernel tool trees.** A new `tool_trees.rs` under
`src/security/local_build/`, with no feature, holds `TOOL_TREES`: for cc-test the namespace
`systems.nonos.tool.cc-test`, the tree `/tmp/cc`, the service name
`tool.cc-test` and the reply name `endpoint.tool.cc-test.reply`
([`Capsule.mk:22`](../userland/capsule_cc_test/Capsule.mk#L22 "CAPSULE_NAMESPACE"));
for rustc-test the same four of its own
([`Capsule.mk:22`](../userland/capsule_rustc_test/Capsule.mk#L22 "CAPSULE_NAMESPACE")).
`tree_of(namespace)` and `tree_of_name(name)` are pure. Units 3, 4b and 6
read them, so the constant lands here, before every unit that needs it.

**The signed peer list of a tool program.** cc-test and rustc-test reach
only `vfs_pool` today because their signed manifests say so
([`Capsule.mk:38`](../userland/capsule_cc_test/Capsule.mk#L38 "CAPSULE_IPC_PEERS"),
[`Capsule.mk:38`](../userland/capsule_rustc_test/Capsule.mk#L38 "CAPSULE_IPC_PEERS")),
and the verified spawn installs that list
([`preflight.rs:75`](../src/kernel_core/process_spawn/capsule_spawn/runner/preflight.rs#L75 "peers_gate")).
On a `nonos-dev-attest` kernel a manifest with no list passes
([`peers_gate.rs:37`](../src/kernel_core/process_spawn/capsule_spawn/runner/peers_gate.rs#L37 "listless_admitted")),
and that is the kernel the tools run on. So a new pure
`tool_peers::admitted(tree, list)` in `src/security/local_build/` holds a
manifest whose namespace has a tool tree to a signed list equal to
[`LOCAL_PEERS`](../src/services/registry/peers.rs#L36 "LOCAL_PEERS"),
`vfs_pool` alone: no list, an empty list, or any other name is
`SpawnError::NoPeerList` with one `[CAP-DENY] tool peers` line. It must
come before the return of a signed list
([`peers_gate.rs:34`](../src/kernel_core/process_spawn/capsule_spawn/runner/peers_gate.rs#L34 "ipc_peers"))
as well as before `listless_admitted`: placed between the two it would
run for listless manifests alone and let a signed `vfs_pool installer`
through. So the whole order moves into a pure
`tool_peers::decide(tree, list, listless)`, answering signed, open or
refused, with `admitted` its tool clause; `peers` calls it first and
only maps its answer to the return and the log line. With no feature it
binds every verified spawn: the signed form, `MkCapsuleLoad` through the
installer, the registry entry, and the store manifests of unit 9. A copy takes the list recorded for its program
([`copy_child.rs:79`](../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/copy_child.rs#L79 "ipc_peers")),
which this check already passed. With that list a tool program cannot
send to the installer, so it cannot ask a `MkCapsuleLoad` in its own
name; unit 2 refuses that load to a rooted parent as well.

- Files: `src/process/core/pcb.rs`, `pcb_hold.rs` (new), `local_build.rs`,
  `tool_mark.rs` (new), `src/syscall/microkernel/data/read.rs`,
  `import_read.rs`, `stat.rs`, `tool_trees.rs` (new) under
  `src/security/local_build/`, `tool_peers.rs` (new), `src/security/local_build/mod.rs`,
  `runner/peers_gate.rs`, `check_tool_peers.py` (new, under `scripts/`), the CI list
  that runs it, and the proofs below.
- Tests that fail on main, each in `userland/kernel_proofs/src/process/local_build/`:
  - `tool_mark_tests.rs`: `rooted` true for `None` and `Some(Some)`, false
    for `Some(None)` alone; `tool` false and `started_by` `None` for a
    missing or ended record;
  - `start_glue_tests.rs`, its data part: the rooted check present in each
    of the three files, before any read; `inherit` copies the whole
    `LocalHold`;
  - `tool_tree_tests.rs`: each entry equal to the namespace, service and
    reply name of its `Capsule.mk`, read by `include_str!`;
  - `tool_peer_tests.rs` (Kani): for a tool namespace, only
    `Some(["vfs_pool"])` passes, whatever `listless_admitted` answers;
    no list, an empty list, `vfs_pool` with one more name, and one other
    name each fail; a namespace with no tree is as today; each case run
    through `decide`, so a signed `vfs_pool installer` with `listless`
    true is refused. Its glue part: `decide` is the first statement of
    `peers`, which holds no other test of `ipc_peers` or
    `listless_admitted` and no `return` before it.
- `check_tool_peers.py` reads every `Capsule.mk` whose namespace
  `TOOL_TREES` names and fails unless it sets `CAPSULE_IPC_PEERS :=
  vfs_pool`; a planted `Capsule.mk` with no list is its self-test.
- Reverts caught: `rooted` as `matches!(.., Some(Some(_)))`; one data call
  with the local check alone; `inherit` leaving `tool` out; the peer rule
  placed after the `listless_admitted` return; the rule applied to
  listless manifests alone, the signed list returned first in `decide`
  or in `peers`; a list holding `vfs_pool` and one more name
  admitted; an entry of `TOOL_TREES` naming another service than its
  `Capsule.mk`.
- Review: is a pid with no record held stricter everywhere `rooted` is
  read; does moving the fields change the order of any lock taken with
  the record; is `vfs_pool` the one peer a tool needs on every route.
