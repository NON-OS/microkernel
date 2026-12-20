# capsule_driver_ufs

Status: wired and signed. The kernel mirror (`src/hardware/ufs_capsule`)
embeds and spawns it under `nonos-capsule-driver-ufs` (the
`microkernel-driver-ufs` build) when the inventory sees a UFS host, and the
kernel block wire client and the installer (`nonos_blk_client`,
`Driver::Ufs`) reach it. Its trust set is in `nonos-data/trust/capsules`,
and the Standard image carries it (`microkernel-full-gui`).

## Role

`capsule_driver_ufs` is the UFS host controller (UFSHCI) driver capsule,
written from JESD223 and JESD220. It owns the PCI function, BAR0, the UTP transfer and
task management lists, one command descriptor and a 64 KiB data region, and
serves each UFS logical unit as a unit on the block wire. QEMU `ufs`
device (with `ufs-lu` units) drives this path.

```text
kernel block wire client / installer
    |
    | block wire (NBW1), units 0..7 = the LUs REPORT LUNS names
    v
driver.ufs0 -- broker MMIO + DMA --> UFSHCI --> UFS device (SCSI LUs)
    |
    `-- polled: no interrupt is bound
```

## Parts

- [The contracts, authority, privacy, lifecycle and failure model](docs/contract.md)
- [The implemented surface, wire format, operating rules, release and verification](docs/release.md)

## Explicit non-goals today

No high-speed gear: the link stays in PWM-G1, one lane, as link startup
leaves it, which is slow on hardware. No interrupts, MCQ, task management,
inline crypto, write booster, RPMB, power management or descriptor writes.
No ACPI-only UFS host. The installer lists unit 0 alone, as it asks every
block wire driver; the client of the kernel reaches all eight.
