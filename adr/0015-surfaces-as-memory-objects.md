# ADR 0015: surfaces become shared memory objects the compositor owns

**Status:** proposed, 2026-12-20, waiting on the object model. Design only: this record changes no code. It cannot be accepted before the memory objects and notifications of ADR 0009 are settled, and it names nothing of their shape.

How to read it. A sentence about the tree cites the file and line it rests on, on main at 98138219d. A sentence marked "proposed" describes code that does not exist. A count comes with the command that produced it.

## Context

The surface registry holds 2,470 code lines in 96 files (`grep -cvE '^\s*(//|$)'` over `src/kernel_core/surface_registry`, d92fe4b52, 2026-12-20). It is shared pixel surfaces with register, share, attach and release, pins tied to mappings, fences, vsync, the attach map and the kernel input ring ([`src/kernel_core/surface_registry/mod.rs:17`](../src/kernel_core/surface_registry/mod.rs#L17 "surface registry")).

## Decision

Proposed:

1. **Stays in ring 0:** the memory object itself (frames, mapping, revocation), the notification, and the capability that names each. These come from the capability object model, not from this record.
2. **Moves to the compositor:** which surfaces exist, who may attach to which, the attach map, fences and vsync as messages, and the order of release. The compositor creates a memory object per surface and transfers a capability to it to the client; the client writes pixels into its own mapping and signals a notification.
3. **The kernel input ring** is not a surface; it moves with the input router or stays, decided with the input router.
4. **The old calls retire** through `src/syscall/microkernel/retired.rs` once no capsule uses them.

## Why the kernel no longer trusts the answer

- A bug in the compositor runs in ring 3. It can show the wrong surface or none; it cannot map a frame it was not given, because the kernel maps a memory object only for a holder of its capability, and revocation is the kernel object model, not the compositor.
- Today the kernel decides who may attach to a surface; after the move the compositor decides that, and the kernel enforces only that a capability names the object. What a client can see is then a policy of the compositor, which is where display policy belongs.

## Limits

- Blocked on ADR 0009: no unit starts before that design is settled.
- Pins tied to mappings and fences carry timing the booted screens show; each step needs screenshots at 1080p and 4K.
- 0.9.5 work.

## Check it yourself

- `python3 tools/nonos-tcb --by-module` before and after.
- Each unit: every shipped kernel profile, `bash nonos-ci/local-checks.sh origin/main`, the proof crates that mount the registry (`python3 -m tools.nonos_proofs_affected --base origin/main --list`), a booted run to the City on Nil with the screens of the release table.
