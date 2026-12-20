# ADR 0021: suspend to idle, ordered in ring 3 and parked in ring 0

**Status:** proposed, 2026-12-20. Design only: this record changes no code. It covers suspend to idle. S3 is out of scope: it needs a waking-vector trampoline, saved processor state and the device grants set up again on resume, and has a record of its own.

How to read it. A sentence about the tree cites the file and line it rests on, on main at the commit this record lands on. A sentence marked "proposed" describes code that does not exist.

## Context

The power and driver capsules need the machine to sleep and wake a hundred times in a row with every driver working after each wake. The kernel offers no sleep state today but soft-off: S3 and S4 stay refused until a resume path exists ([`src/hardware/broker/acpi/sleep_request.rs:18`](../src/hardware/broker/acpi/sleep_request.rs#L18 "S3 and S4")). Suspend to idle keeps memory powered and needs no resume path: the processors stop in their deepest idle state and the devices are quiet until a wake event.

## What the code does today

1. **The broker can stop a device.** `quiesce_all` stops bus mastering on every claimed device ([`src/hardware/broker/claim/quiesce_all.rs:29`](../src/hardware/broker/claim/quiesce_all.rs#L29 "quiesce_all")), today only for the shutdown wipe ([`:18`](../src/hardware/broker/claim/quiesce_all.rs#L18 "shutdown wipe")); `quiesce_held` stops one ([`src/hardware/broker/claim/release.rs:67`](../src/hardware/broker/claim/release.rs#L67 "quiesce_held")).
2. **The idle levels are known but unused.** The low-power idle levels `capsule_acpi` hands over are kept with the rule that a container state may be entered only when every processor in it asked for it ([`src/hardware/broker/acpi/idle_levels.rs:18`](../src/hardware/broker/acpi/idle_levels.rs#L18 "container")); no kernel idle path enters one yet.

## Decision

Proposed:

1. **The order lives in ring 3.** The power service decides when to suspend (lid, menu, idle time), asks each driver over IPC to quiesce, waits for every answer up to a deadline it chooses, and only then asks the kernel. After the wake it tells each driver to resume, in the reverse order. The service restarts a driver that does not answer; the kernel waits for no capsule.
2. **The kernel half is one call.** A new call, gated by a capability only the power service holds, names the interrupt lines that may wake the machine, each one the caller or a driver it supervises already holds. The kernel stops the scheduler from running user work, parks every other processor in the deepest idle level its container allows, arms the named lines, waits on the boot processor, and on the first wake brings the processors back and returns which line woke it.
3. **Nothing is torn down.** Memory, page tables, the IOMMU domains and every grant stay as they are, so the wake needs no state restored and no grant set up again. This is what keeps S3 out of this record.
4. **Bounded.** The call refuses while a shutdown or another suspend is in progress, and a wake line the caller does not hold is refused before anything is parked.

## Why the order is not trusted

- The service decides only when to sleep and in what order drivers stop; a wrong order costs a driver its state, not isolation. No address space, grant or IOMMU domain changes, so no capsule gains or loses a path to memory across a suspend.
- The kernel takes no capsule word on whether drivers stopped: no grant changes across the suspend, so a device still active reaches only what it could reach while the machine is awake.
- Only the holder of the capability can park the machine, and it can wake it only through lines it already holds.

## Limits

- This adds kernel code: the call, the park and the wake. It is the smallest half the feature allows, and the count is measured when the unit is built.
- The deepest idle level per processor depends on what `capsule_acpi` reports; with no levels the processors halt, which saves less power but sleeps and wakes the same.
- S3, the waking vector and grants on resume are left to the owner first.

## Check it yourself

- A host model of the park and wake order and of the wake-line check, in a proof crate.
- Each unit: every shipped kernel profile, `bash nonos-ci/local-checks.sh origin/main`, `python3 tools/nonos-tcb`, and a booted run on Nil: suspend and wake 100 times, with the driver suites at their recorded counts after the last wake.
