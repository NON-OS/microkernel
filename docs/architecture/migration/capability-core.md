# Migration: the capability core into the running kernel

Target design: [07-target-object-model.md](../07-target-object-model.md) (Table, derivation and revocation), [08-target-syscall-surface.md](../08-target-syscall-surface.md) (`KCPY`, `KMNT`, `KMOV`, `KDEL`, `KRVK`, `KIDN`). Phase 3 of [13-migration-plan.md](../13-migration-plan.md).

## Current state

`src/capabilities/core` is the capability core of the target object model: one pure `step` over the capability table of every process ([step](../../../src/capabilities/core/step.rs#L29 "step")), written to be extracted whole. Aeneas extracts it (`verification/extraction/lean/NonosExtraction/ModCapabilitiesCoreStep`), and [formal/proof-targets.md](../../../formal/proof-targets.md) states its refinement of `Formal.Cap.Step`.

The running kernel holds the core state under one lock, `capabilities::held` ([`src/capabilities/held.rs:39`](../../../src/capabilities/held.rs#L39 "HELD")), which opens the table of a process when the process table takes it ([`src/capabilities/held.rs:52`](../../../src/capabilities/held.rs#L52 "open_process")). The six calls of step 4 have numbers ([mk2.rs](../../../src/syscall/abi/registry/mk2.rs#L32 "KCPY")) and handlers that run one `step` each ([`src/syscall/microkernel/capability/objects.rs:52`](../../../src/syscall/microkernel/capability/objects.rs#L52 "sys_obj_copy")). The table of step 1 is in the tree: `Table.slots` is a `Vec<Option<Cap>>` as long as the process asked for at creation and never longer than `SLOTS` ([types.rs](../../../src/capabilities/core/types.rs#L75 "slots"), [`src/capabilities/core/types.rs:27`](../../../src/capabilities/core/types.rs#L27 "SLOTS")); a process opens with `OPEN_SLOTS` slots ([`src/capabilities/held.rs:37`](../../../src/capabilities/held.rs#L37 "OPEN_SLOTS")).

The 44-bit word stays beside it (`ProcessSpawn` is bit 44, [`src/capabilities/types/defs.rs:84`](../../../src/capabilities/types/defs.rs#L84 "ProcessSpawn")), and `sys_cap_grant`, `sys_cap_revoke` and `sys_cap_check` ([`src/syscall/microkernel/capability/handlers.rs:36`](../../../src/syscall/microkernel/capability/handlers.rs#L36 "sys_cap_grant")) still set, clear and test bits of it. The task limit is `MAX_TASKS`, 4,096 ([`src/process/core/table/thread_room.rs:31`](../../../src/process/core/table/thread_room.rs#L31 "MAX_TASKS")).

The target design allows a table smaller than 4,096 slots ("a flat capability table of up to 4,096 slots, allocated with the process"). The steps below are the plan as written; the paragraphs above say which parts the tree already holds.

## Steps

1. **A table sized at creation.** `Table.slots` becomes a `Vec<Option<Cap>>` whose length, at most `SLOTS`, is fixed when the process is created; a handle at or past it is `BadHandle`, as handle 0 is today. Aeneas extracts `Vec` length, index and index_mut (they appear across `NonosExtraction`), so the core stays extractable. `handle_ok` takes the length of the table. The refinement of Copy, Mint, Move and Delete is re-run over the new extraction; `Formal.Cap.Plat.slots` becomes per process.
2. **Tables by pid, sparse.** The kernel keeps the tables of the core in one `Vec<Table>` indexed by pid, with a dead pid entry an empty table of no slots (a few dozen bytes). The table of a process is created at spawn with the capacity its manifest asks for, bounded by `SLOTS`, and emptied at exit after its slots are deleted, as `Formal.Cap` requires of process exit.
3. **One lock, one entry.** All six calls take the tables' lock, run `capabilities::core::step` once, and release it. The lock order is recorded beside `caps_lock_order_tests` in kernel_proofs ([kernel_proofs](../../../userland/kernel_proofs/src/lib.rs#L31 "caps_lock_order_tests")).
4. **The six calls beside the old ones.** `KCPY`, `KMNT`, `KMOV`, `KDEL`, `KRVK` and `KIDN` get syscall numbers, rows in the capability table (`src/syscall/contract/cap_table`) and handlers that copy their arguments in, call `step` and copy the result out. The 44-bit word and its three calls stay until phase 5.
5. **First holders.** Init receives the root capabilities at boot; spawn installs a child from its verdict. From this step the refinement theorems hold of code the image runs, and the scoreboard counts them.
6. **Endpoints and notifications made.** `core::create` puts the root capability of a new object, every right of its kind, in an empty slot that the class mask admits (class IPC, bit 3), as `Step.create` does; it is a function of its own beside `step`, so the five refinement theorems over `step` are untouched, and its own is target E5. `core::objects` gives each object an id, the generation above a 16-bit index ([`src/capabilities/core/objects.rs:29`](../../../src/capabilities/core/objects.rs#L29 "OBJECTS")). When all 65,536 indices are in use, a sweep frees every index that no capability names and no thread waits on, so the kernel holds at most 65,536 objects (38 bytes each: generation, kind, use flag, free-list entry, queue and word; 2.5 MB) however long it runs, and an id is never given twice.
7. **IPC transfer.** `Call` gains the transfer of `Formal.Cap.Step.transfer` (a send over an endpoint held with Send and Grant), extracted and refined as Copy is, and Revoke `hipc` hypothesis (E4) is discharged by it.

Each step lands with its tests, its extraction regenerated in the same commit, and the refinement build passing; a step that changes the core is not merged while any of the five refinement theorems fails to build.

## Measures

- Bytes per process for a table of n slots: 40 n plus the `Vec` header, against 163,856 for a fixed table of 4,096 slots.
- Latency of each of the six calls, cycles from entry to return on the same machine for every build, published with commit, machine and command.
