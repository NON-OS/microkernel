# capsule_driver_usb_msc

## Role

`capsule_driver_usb_msc` is the USB Mass Storage class capsule. It finds one
SCSI-transparent BOT device on the ports of the driver.xhci0, runs BOT/SCSI over the bulk
pipes driver.xhci0 keeps for it, and serves whole 512-byte sectors to the
the block layer of kernel (`src/hardware/usb_msc_capsule`).

```text
USB flash / disk
        |
        v
driver.xhci0 -- descriptors + bulk transfers
        |
        v
driver.usb_msc0 -- BOT/SCSI framing --> the kernel block layer
```

The capsule is not a host-controller driver and is not a filesystem. PCI
ownership, MMIO, IRQ routing, DMA, xHCI rings, endpoint configuration, and bulk
transfer scheduling stay in `driver.xhci0`. Filesystems, partitioning, caching,
and encryption stay above the block layer.

## Parts

- [The microkernel and interface contracts, authority, privacy and persistence](docs/contract.md)
- [The runtime lifecycle, the failure model and the implemented surface](docs/lifecycle.md)
- [Wire format, state, operating rules, release and verification](docs/release.md)

## Explicit non-goals today

Not here: UAS with commands queued, UAS task management, more than one
logical unit served at a time, write-protect detection and UNMAP,
filesystems, partitions, caching and encryption. Descriptor-format sense is
not decoded: one counts as a UNIT ATTENTION, so a reader that uses it still
has a change seen, and the generation rises after any request that failed
with one. Two sticks of one make, size and serial number cannot be told
apart once the one served has left its port. Stall and phase-error recovery
follow BOT 6.6 and 5.3.4; a failed command is not retried beyond that and
the check after it. A stick let go holding writes no flush has put down is
served no more that boot ([lifecycle](docs/lifecycle.md#runtime-lifecycle)).
