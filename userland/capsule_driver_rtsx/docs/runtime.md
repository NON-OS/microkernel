# capsule_driver_rtsx: runtime and release

How the driver starts and runs, how it fails, what it implements, the state it owns, its operating rules and its release gates.

## Runtime lifecycle

Start: find the reader, claim, map and init within libc `bring_up`
bounded retries. Bus Master goes on only once the command and DMA engines
a dead owner may have left armed are stopped and the chip has answered
the reset and flush after the stops (`setup/master.rs`); never before,
and never on a refusal. Run: the slot is looked at before every request that
reaches the card and every 500 ms between them. The first card identified
is served. The served card taken out answers -123 until it is back; a card
of another CID in its place, or one that cannot be identified there, ends
service (-19) for good, since two cards of one size cannot be told apart by
size. A card-detect change latched in BIPR has the card identified again.
Teardown powers a card down, stops both engines, masks BIER and writes the
PCI command with Bus Master clear before the claim is released (C2). The
release is the real guard; the clear of the driver takes effect once the
kernel stores exact bits.

## Failure model

Every step that stops is named: `rtsx: <step>: <reason>`. A request the
card fails has it power-cycled and identified again before the next (C1).
Every wait is by elapsed time, parked between polls past its first
millisecond, with a named failure (C7). A card pulled during a transfer
ends it at once and no CMD12 goes to an empty slot; an all-ones BIPR stops
both engines. A failed write still gets the programming wait (after
CMD12 if multi-block). The longest request, the card identified again
(about 10.5 s) and then a write with every step at its limit (23.3 s),
ends inside the 35 s wait of the kernel for a reply (`worst_case_tests.rs`).

## Current implemented surface

Chip bring-up in rtsx_pci_init_hw order with the ops of the RTS5227 family;
card power-up as the MMC core drives this host; CMD0, 8, ACMD41, CMD2, 3,
9, 7, 16, ACMD6; 25 MHz, 4-bit bus; ADMA reads (CMD17, 18) and writes
(CMD24, 25), CMD12, and CMD13 until programmed.

## State ownership

The capsule alone owns the claimed reader, its register mapping, the two
DMA buffers and the medium state. The kernel owns the IOMMU domain, the
grants and the choice of its disk.

## Operating rules

32-bit DMA only. Interrupt pin off. A card past what a 32-bit argument
reaches is refused. Vendor settings past config offset 255 are not read.

## Release target

0.9.3 at the earliest: owner certificate, mk/20-build.mk include, kernel
spawn and block backend, then a photo from a laptop.

## Release evidence

None on hardware. Proofs and builds only (see Verification).

## Release checklist

- [ ] Trust certificate and manifest from the project
- [ ] mk/20-build.mk, kernel spawn and a kernel block backend
- [ ] `log rtsx` photo: reader up, card served, read and written
