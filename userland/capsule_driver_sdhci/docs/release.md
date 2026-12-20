# capsule_driver_sdhci: wire, state, rules and release

This page gives the wire format, the state the driver owns, its operating rules, and its release target, evidence and checklist.

## Wire format

Requests use the block wire 20-byte header under magic `0x4E425731`
(`NBW1`), version `1`. Replies repeat the header, then a 4-byte status, then
the payload. GEOMETRY answers lba_count u64, lba_bytes u32 (512),
max_transfer_bytes u32 (32768) and flags u32 (bit 0 removable, bit 1 read
only, bit 2 media present). READ and WRITE carry lba u64 and count u32;
WRITE follows them with the data. IDENTIFY answers the model of the part and
serial and its medium: 1 eMMC, 2 SD.

## State ownership

The capsule owns the host claim, the slot window, the descriptor page, the
data buffer and the state of the card. The kernel block layer owns sector
mapping, disk selection and every filesystem above it.

## Operating rules

- Serve an embedded slot or a known Intel eMMC host; a removable slot only
  on a machine with neither.
- Never send data to a card GEOMETRY has not described.
- Never answer a request outside the disk or larger than one buffer.
- Reset the host before any DMA region is mapped or bus mastering goes on.
- Quiesce the host before any DMA region is freed, and never unmap one by
  hand: the release frees them.
- Report every failure upward; never retry a write silently.

## Release target

A signed SD host capsule serving eMMC and SD cards, on any SDHCI function
and on ACPI-declared hosts, on the block wire.

## Release evidence

Release requires the eMMC path proved against the host model, a boot on an
Intel eMMC laptop that installs to and boots from the eMMC, and QEMU
`sdhci-pci` with an SD card once SD cards are served.

## Release checklist

- Signed manifest, publisher keys and kernel mirror present.
- `userland/emmc_proofs` passes.
- An eMMC laptop boots from its eMMC through `driver.sdhci0`.
- Teardown stops the host, writes bus mastering off, unmaps the window and
  releases the claim, which frees both DMA regions.
