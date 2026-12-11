# Migration: the capability core into the running kernel

Target design: [07-target-object-model.md](../07-target-object-model.md) (Table, derivation and revocation), [08-target-syscall-surface.md](../08-target-syscall-surface.md) (`KCPY`, `KMNT`, `KMOV`, `KDEL`, `KRVK`, `KIDN`). Phase 3 of [13-migration-plan.md](../13-migration-plan.md).

## Current state

`src/capabilities/core` is the capability core of the target object model: one pure `step` over the capability table of every process, written to be extracted whole. Aeneas extracts it with no axiom (`verification/extraction/lean/NonosExtraction/ModCapabilitiesCoreStep`), and Copy, Mint, Move and Delete refined `Formal.Cap.Step` on the fixed-array core. The core now keeps `Vec` tables with a derivation index, and those refinements are open until they are re-proved against it (M2, `formal/depth/progress.md`). Revoke is stated as proof target E4 ([formal/proof-targets.md](../../../formal/proof-targets.md)).

Nothing in the kernel calls it. The capabilities of a process are still a 44-bit word (`src/capabilities/types/defs.rs`), and `sys_cap_grant`, `sys_cap_revoke` and `sys_cap_check` (`src/syscall/microkernel/capability/handlers.rs`) set, clear and test bits of it. The refinement theorems therefore hold of code no image runs; [formal/SCOREBOARD.md](../../../formal/SCOREBOARD.md) says so.

Two properties of the data of the core keep it out of the kernel as written:

| Property | Where | Cost |
|---|---|---|
| Every table is `[Option<Cap>; 4096]` | `src/capabilities/core/types.rs`, `Table` | `Option<Cap>` is 40 bytes, so a table is 163,856 bytes whatever the process holds |
| `step` takes `&mut [Table]` indexed by pid | `src/capabilities/core/step.rs` | one table per pid up to the highest live pid: at the 4,096-task limit (`src/process/core/table/thread_room.rs`), 671 MB |

The target design already allows a table smaller than 4,096 slots ("a flat capability table of up to 4,096 slots, allocated with the process"); the core does not yet.

## Steps

1. **A table sized at creation.** `Table.slots` becomes a `Vec<Option<Cap>>` whose length, at most `SLOTS`, is fixed when the process is created; a handle at or past it is `BadHandle`, as handle 0 is today. Aeneas extracts `Vec` length, index and index_mut (they appear across `NonosExtraction`), so the core stays extractable. `handle_ok` takes the length of the table. The refinement of Copy, Mint, Move and Delete is re-run over the new extraction; `Formal.Cap.Plat.slots` becomes per process.
2. **Tables by pid, sparse.** The kernel keeps the tables of the core in one `Vec<Table>` indexed by pid, with a dead pid entry an empty table of no slots (a few dozen bytes). The table of a process is created at spawn with the capacity its manifest asks for, bounded by `SLOTS`, and emptied at exit after its slots are deleted, as `Formal.Cap` requires of process exit.
3. **One lock, one entry.** All six calls take the tables' lock, run `capabilities::core::step` once, and release it. The lock order is recorded beside `caps_lock_order_tests` in kernel_proofs.
4. **The six calls beside the old ones.** `KCPY`, `KMNT`, `KMOV`, `KDEL`, `KRVK` and `KIDN` get syscall numbers, rows in the capability table (`src/syscall/contract/cap_table`) and handlers that copy their arguments in, call `step` and copy the result out. The 44-bit word and its three calls stay until phase 5.
5. **First holders.** Init receives the root capabilities at boot; spawn installs a child from its verdict. From this step the refinement theorems hold of code the image runs, and the scoreboard counts them.
6. **Endpoints and notifications made.** `core::create` puts the root capability of a new object, every right of its kind, in an empty slot that the class mask admits (class IPC, bit 3), as `Step.create` does; it is a function of its own beside `step`, so the five refinement theorems over `step` are untouched, and its own is target E5. `core::objects` gives each object an id, the generation above a 16-bit index. When all 65,536 indices are in use, a sweep frees every index that no capability names and no thread waits on, so the kernel holds at most 65,536 objects (38 bytes each: generation, kind, use flag, free-list entry, queue and word; 2.5 MB) however long it runs, and an id is never given twice.
7. **IPC transfer.** `Call` gains the transfer of `Formal.Cap.Step.transfer` (a send over an endpoint held with Send and Grant), extracted and refined as Copy is, and Revoke `hipc` hypothesis (E4) is discharged by it.

Each step lands with its tests, its extraction regenerated in the same commit, and the refinement build passing; a step that changes the core is not merged while any of the five refinement theorems fails to build.

## Measures

- Bytes per process for a table of n slots: 40 n plus the `Vec` header, against 163,856 today.
- Latency of each of the six calls, cycles from entry to return on the same machine for every build, published with commit, machine and command.
