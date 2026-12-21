# ADR 0022: one table for the built-in capsule spawners

**Status:** proposed, 2026-12-20. Design only: this record changes no code. It covers the spawn functions under `src/userspace/capsule_*`; the spawn path they call and the boot plan that calls them stay as they are.

How to read it. A sentence about the tree cites the file and line it rests on, on main at the commit this record lands on. A sentence marked "proposed" describes code that does not exist.

## Context

Ring 0 holds 78 directories under `src/userspace/capsule_*` (counted on main, 2026-12-20). 77 of them have a `spawn.rs` that fills the same record, and 69 of those end in the same call. The clipboard is the shape of all of them:

1. **Constants.** A name, a service port, a reply inbox and port, the user target and a capability mask ([`src/userspace/capsule_clipboard/spawn.rs:33`](../src/userspace/capsule_clipboard/spawn.rs#L33 "SERVICE_NAME"), [`:38`](../src/userspace/capsule_clipboard/spawn.rs#L38 "REQUIRED_CAPS")).
2. **The trust anchor.** Decoded from the baked policy on every spawn ([`:41`](../src/userspace/capsule_clipboard/spawn.rs#L41 "decode_trust_anchor")).
3. **The record.** `CapsuleSpecVerified` with those constants and the four baked pieces ([`src/kernel_core/process_spawn/capsule_spawn/spec.rs:38`](../src/kernel_core/process_spawn/capsule_spawn/spec.rs#L38 "CapsuleSpecVerified")).
4. **The call and the state.** `spawn_verified` with no clock ([`src/userspace/capsule_clipboard/spawn.rs:56`](../src/userspace/capsule_clipboard/spawn.rs#L56 "spawn_verified")), then the pid into a static `CapsuleState` ([`:57`](../src/userspace/capsule_clipboard/spawn.rs#L57 "set_alive")).

The baked pieces come from `capsule_elf!` and `capsule_trust!` ([`src/kernel_core/capsule_piece.rs:35`](../src/kernel_core/capsule_piece.rs#L35 "capsule_elf")), and a built-in capsule with an empty piece does not compile ([`src/userspace/capsule_clipboard/embed.rs:43`](../src/userspace/capsule_clipboard/embed.rs#L43 "assert")). The boot plan names each spawner by function and state ([`src/userspace/init/spawn_plan/desktop_services.rs:95`](../src/userspace/init/spawn_plan/desktop_services.rs#L95 "spawn_clipboard_capsule")).

Eight spawners leave the shape: two pass an argument vector (`capsule_lab_probe`, `capsule_net_raw`), two pass a start record and stdio (`capsule_spawn_proof`, `capsule_terminal`), and four spell the call another way (`capsule_proof_io`, `capsule_prove`, `capsule_prove_fetch`, `capsule_tide`). `capsule_recon_probe` has no spawner.

## Decision

Proposed:

1. **One row per capsule.** A `const` row holds what differs: name, service port, reply inbox and port, capability mask, debug tag, and the four pieces from the existing macros. The `embed.rs` of each capsule and its empty-piece assertion stay as they are.
2. **One spawn function.** It decodes the anchor, builds `CapsuleSpecVerified` from the row and calls `spawn_verified` with no clock, exactly as each copy does now, and marks the state of the row.
3. **Names kept.** Each `spawn_*_capsule` and `shared_state` stays, as a one-line call into the table, so the boot plan and every other caller are unchanged.
4. **Only the common shape moves.** The eight spawners that leave it keep their own code. A row never grows a field for one capsule.
5. **One capsule per unit at first.** The first unit moves one spawner and lands the host test below; the rest follow in groups, each with the same test.

## Why it is safe

- The spawn path, `spawn_verified` and everything it checks are not changed; the table only fills the record those checks read.
- The table is ring 0 code built from constants. No capsule supplies a row, so no capsule can change what another is spawned with.
- The proof that nothing changed is a host test that builds the record for every moved capsule from the old constants and from its row, and compares name, ports, inbox, mask, tag, target and the bytes of all four pieces.

## Limits

- The saving is the repeated record and call. The count is measured when each unit lands, not promised here.
- The eight odd spawners stay, so the directory count drops only when a capsule moves whole.
- A booted run is still needed per unit: the test proves the record, not the spawn order of the boot plan.

## Check it yourself

- The host test above, in a proof crate that mounts the moved spawners and the table with `#[path]`.
- Each unit: every shipped kernel profile, `bash nonos-ci/local-checks.sh origin/main`, `python3 tools/nonos-tcb`, and a booted run on Nil to the City with every moved capsule alive.
