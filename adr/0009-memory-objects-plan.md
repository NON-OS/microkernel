# ADR 0009, plan: units in landing order, proofs, open questions

Part of [ADR 0009](0009-memory-objects.md), status accepted. Everything on this page is proposed unless it cites main.

## Shape of each unit

Every unit is one call or one rule, and lands alone with:

- its core change under `src/capabilities/core/`, pure and host-testable, and its handler under `src/syscall/microkernel/capability/`;
- its ABI entry: a FourCC in `abi/syscalls.toml`, a `[desc.*]` gate and a bound in `[limits]`, the way `KNEW` is published ([`abi/syscalls.toml:206`](../abi/syscalls.toml#L206 "KNEW"));
- host tests in the capability core proof crate, which mounts the core whole ([`userland/kernel_proofs/src/cap_core/mod.rs:23-24`](../userland/kernel_proofs/src/cap_core/mod.rs#L23-L24 "core_rule")), one test per refusal of the [rules](0009-memory-objects-rules.md) table and one per invariant;
- the extraction kept current: a new module `capabilities_core_memory` beside `capabilities_core_quota` and `capabilities_core_step` ([`verification/extraction/module/README.md:43-44`](../verification/extraction/module/README.md#L43-L44 "capabilities_core_step")), with its refinement theorem, written with the formal session;
- one ring-3 user: a case of the `life` test of the attack capsule, which already makes endpoints and notifications through the C library wrapper ([`userland/capsule_attack/src/life.rs:99`](../userland/capsule_attack/src/life.rs#L99 "object_new"), [`userland/libc/src/caps/endpoint.rs:34`](../userland/libc/src/caps/endpoint.rs#L34 "object_new")). Those two paths are outside the capability lane and go through the coordinator.

## Units

| Unit | Change | Invariant its proof holds |
|---|---|---|
| 1 | this record | none |
| 2 | `KIND_MEMORY`, its rights, the page budget in `Quota`; `KMEM` makes a zeroed object | pages charged equal the pages of live objects each pid made; no object past the budget |
| 3 | `KIND_ADDRESS_SPACE` and `KASN`; page-table frames charged | as unit 2, with table frames |
| 4 | the mapping record, `KMAP` and `KUNM` | no two rows overlap in one space; every row names a live slot of its object; W^X rules 1 and 2 |
| 5 | revocation and deletion unmap rows; the sweep waits for rows | after `KRVK` or `KDEL` no row names a cleared slot; an object with a row is never freed |
| 6 | `KSEL` | a sealed object has no row with write; the frame invariant of the rules page |
| 7 | `KPRT` | W^X rule 3; downward only on a started space |
| 8 | `KACP` | every byte written lies in a row with write, one frame at a time |

Units 2 and 3 can land in either order; 4 needs both; 5 to 8 need 4. The booted run for units 4 to 8 is one job through the coordinator per unit, with the `life` case log as its proof.

## What the surface registry becomes

The surface registry is budgeted at 0 lines in the target ([`docs/architecture/13-migration-plan.md:53`](../docs/architecture/13-migration-plan.md#L53 "surface_registry")). After unit 6 a shared buffer is a MemoryObject, a share is a `KCPY` with `Map` or `MapWrite` to the receiver, and taking a share back is `KRVK`, which now unmaps. Moving the display and its clients onto that belongs to the ring 0 moves lane; this record fixes only the interface it builds on.

## Open questions

1. The page limits: 16,384 and 262,144 pages are proposals, measured against nothing yet. A count of the frames each capsule maps on a booted image would set them.
2. `MAPPINGS`, the bound on rows: 16,384 is a proposal of the same kind.
3. `KNEW` has no row in the table of the surface page ([`docs/architecture/08-target-syscall-surface-calls.md:39`](../docs/architecture/08-target-syscall-surface-calls.md#L39 "KNEW")). Either the table gains it or `KMEM` and `KASN` stay separate calls and `KNEW` keeps endpoints and notifications; this record assumes the second.
4. ASID exhaustion: whether `KASN` refuses or the space waits for an ASID at start.
5. How long the memory calls of today run beside these, open on the decisions page ([`docs/architecture/15-decisions.md:34`](../docs/architecture/15-decisions.md#L34 "coexist")).
