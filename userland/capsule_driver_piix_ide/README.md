# capsule_driver_piix_ide

## Role

`capsule_driver_piix_ide` drives the Intel PIIX3 and PIIX4 IDE controllers
(PCI 8086:7010, 8086:7111) and the ATA disks on their two channels: the
disk controller of QEMU `pc` machine, the default of VirtualBox (IDE, PIIX4
or PIIX3) and Hyper-V Generation 1. It serves each disk on the block wire
(`NBW1`) the kernel block layer and the installer read.

```text
kernel block layer / installer --NBW1 (unit = slot)--> driver.piix_ide0
                                                           |
          task file per command -> bus master engine -> 64 KiB buffer in DMA
```

## Parts

- [The microkernel and interface contracts, authority, privacy and persistence](docs/contract.md)
- [The runtime lifecycle, the failure model and the implemented surface](docs/lifecycle.md)
- [Wire format, state, operating rules, release and verification](docs/release.md)

## Explicit non-goals today

No packet devices (CD and DVD drives: SCSI commands in packets, for
`nonos_scsi`), no PIO data transfers, no transfer mode programming (a
virtual controller needs none), no other vendors' IDE controllers, no
command queueing, no hot plug.
