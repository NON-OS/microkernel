# IOMMU: The posture line

Part of [IOMMU](iommu.md).

## The posture line

`report_posture` prints the state once DMA protection has been set up, right
after paging, and prints the first line again whenever the count changes
([`src/memory/iommu/posture.rs:38-71`](../../src/memory/iommu/posture.rs#L38-L71 "report_posture")):

```
[IOMMU] <none|intel-vt-d|amd-vi> present, enforcing=<0|1>, unconfined grants=<n>, identity devices=<n>
[IOMMU] capabilities aw=<bits> ir=<0|1> snoop=<0|1> pages=<mask> domains=<n>
```

`enforcing=1` together with `unconfined grants=0` means that every DMA buffer
the broker has granted is confined, because `unconfined_grants` counts every
grant made without a domain ([`src/memory/iommu/unconfined.rs:44-55`](../../src/memory/iommu/unconfined.rs#L44-L55 "unconfined_grants")). It does not
mean every device is confined: a device firmware reserved memory for keeps that
memory while no capsule has claimed it. `identity devices` counts the devices
the unit still lets reach all of memory, through an identity map on VT-d or a
passthrough device table entry on AMD-Vi; bring-up leaves none, as every device
starts blocked or in a domain of its reserved memory, and the line is printed
again when a claim or a release changes the count
(`src/memory/iommu/posture_line.rs`). Only `enforcing=1`, `unconfined grants=0`
and `identity devices=0` together mean that no device reaches memory outside
the grants of a capsule and its own reserved memory. On a machine with no remapping
hardware the boot prints `[IOMMU] no DMAR remapping unit and no IVRS table;
IOMMU domains refused; DMA is unrestricted` and selects `IommuVendor::Absent`
([`src/arch/x86_64/iommu/backend/select.rs:65-66`](../../src/arch/x86_64/iommu/backend/select.rs#L65-L66 "Absent")).

## Before the kernel tables

From kernel entry until DMA protection is brought up, after paging
(`src/kernel_core/init/entry/microkernel_init.rs:52`), the tables of the kernel itself
confine nothing. In that window:

- PCI is enumerated and interrupts are on (`init_core_systems.rs:49-53`).
- The boot pass clears Bus Master on every endpoint but a display
  (`src/bus/pci/assign/boot_command.rs`); a display keeps it, because the
  scanout of the firmware that the boot console draws on reads through it. Bridges are
  skipped (`src/bus/pci/assign/run.rs`).
- Bus Master is a request to a device. A function firmware left mastering,
  until the boot pass rewrites its Command register, and a display until the
  IOMMU blocks it or a capsule claims it, can reach memory. A hostile device
  ignores the bit at any time.

What covers the window is the pre-boot DMA protection of the firmware itself: VT-d
protected memory regions or translation, or the tables of an AMD-Vi unit, kept
until the kernel tables are live (`src/arch/x86_64/iommu/handover.rs`). On
firmware that leaves none, the window is open to a device that masters on its
own (NKA-2026-140).

The length of the window is in the serial log of every boot, as `[BENCH] <ms> <event>`
lines (`src/sys/bench/mark.rs`, milliseconds since kernel entry):
`kernel_pci_ready` is where the boot pass leaves a display mastering,
`dma_protection_start` and `dma_protection_live` bracket the IOMMU bring-up
(`src/kernel_core/init/entry/init_dma_protection.rs`). The window the kernel
owns is `dma_protection_live` less 0; the part with a display mastering after
the boot pass, `dma_protection_live` less `kernel_pci_ready`. A measured value
for a machine comes with the commit and the log it was read from.

## AMD-Vi

`init` for AMD-Vi first takes every unit back from firmware, because a unit left
enabled would translate every device through tables built for the
drivers of the firmware itself (`src/arch/x86_64/iommu/amd_vi/init.rs`). `microkernel-core` builds
`nonos-iommu-amdvi`, so the kernel then drives the units through `bringup`:
one shared device table in which every requester id starts blocked, IV set
with no table so its interrupts are refused, a device with IVMD ranges keeping
those, per capsule domains, and a remapping table per device that binds an
interrupt ([`src/arch/x86_64/iommu/amd_vi/intr/table.rs:43-59`](../../src/arch/x86_64/iommu/amd_vi/intr/table.rs#L43-L59 "table_of")). The boot prints
`[AMD-VI] IOMMU translation enabled, units=<n> reserved=<n>`.

## Trying it in QEMU

The build has a boot with an emulated Intel IOMMU.
`nonos-mk-run-iommu-serial-log` builds the desktop image and runs QEMU under
TCG, without hardware acceleration, so it is slow; it writes the serial log to
`QEMU_IOMMU_SERIAL_LOG`, the path it prints ([`mk/40-boot-verify.mk:157-169`](../../mk/40-boot-verify.mk#L157-L169 "QEMU_IOMMU_SERIAL_LOG")):

```
make nonos-mk-run-iommu-serial-log
```

No run of this target is recorded for this release, so no log from it is quoted
here.
