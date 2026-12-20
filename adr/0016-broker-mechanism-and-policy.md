# ADR 0016: the broker keeps the windows, a device manager picks the driver

**Status:** accepted, 2026-12-20. Design only: this record changes no code. Port I/O and DMA for devices outside an enforcing IOMMU keep their kernel rules as they are.

How to read it. A sentence about the tree cites the file and line it rests on, on main at 75ffc1035. A sentence marked "proposed" describes code that does not exist. A count comes with the command that produced it.

## Context

The broker holds 15,216 code lines in 567 files (`grep -cvE '^\s*(//|$)'` over `src/hardware/broker`, d92fe4b52, 2026-12-20). Two things share it: mechanism, the MMIO, IRQ and DMA windows it maps and enforces, and policy, which driver may claim which device.

## What the code does today

1. **Policy is a static table.** Each driver row, keyed by the service name the kernel registers at spawn, names the PCI functions or ACPI records it may claim ([`src/hardware/broker/scope.rs:17`](../src/hardware/broker/scope.rs#L17 "Which devices a driver may claim"), [`src/hardware/broker/scope_table.rs:5`](../src/hardware/broker/scope_table.rs#L5 "scope rows")).
2. **Mechanism decides the tables a grant runs in** ([`src/hardware/broker/holder_choice.rs:17`](../src/hardware/broker/holder_choice.rs#L17 "Which tables")) and the claim lifecycle: claim, hold, reset, restore, release, quiesce, wipe ([`src/hardware/broker/claim/mod.rs:17`](../src/hardware/broker/claim/mod.rs#L17 "Device claims")).

## Decision

Proposed:

1. **Stays in ring 0:** every window, its mapping and its revocation; IRQ bind and the IOMMU domain of each grant; the claim lifecycle; and, for any device that is not confined by an IOMMU, the choice of its driver too.
2. **Moves to `capsule_devmgr`:** the scope table and the choice of driver, for devices behind an enforcing IOMMU only. The kernel hands the device manager one claim capability per such device at boot; the manager transfers it to the driver it picks, with the capability transfer of the object model.
3. **The driver claims with that capability,** and the kernel maps the windows of that device alone, in the IOMMU domain of the driver.

## Why the kernel no longer trusts the answer

- A bug in the device manager runs in ring 3 and holds only claim capabilities; it maps nothing itself.
- A wrong choice gives a device to the wrong driver. Behind an enforcing IOMMU that driver still reaches only its own memory and its own windows, so no capsule gains a path to kernel memory or to another capsule. Data on a disk stays sealed by cryptoblock (ADR 0014).
- A device outside an enforcing IOMMU keeps its kernel row: the move applies only where the IOMMU bounds what a wrong choice can reach.

## Limits

- Depends on the capability transfer of the object model and on the driver capsules agreeing the scope rows.
- The split leaves a kernel table for unconfined devices; the count that leaves ring 0 is measured per unit, never promised.

## Check it yourself

- `python3 tools/nonos-tcb --by-module` before and after.
- Each unit: every shipped kernel profile, `bash nonos-ci/local-checks.sh origin/main`, `kernel_proofs` and the broker proof crates (`python3 -m tools.nonos_proofs_affected --base origin/main --list`), a booted run on Nil with every driver suite of `docs/release/0.9.4/runtimes-booted.md` at its recorded count.
