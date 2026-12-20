# capsule_driver_pcnet: lifecycle, wire and release

This page covers how the capsule starts, runs and stops, how it fails, what it
implements today, the wire format, the state it owns, its operating rules, its
release target, the release evidence and the release checklist.

## Runtime lifecycle

Claim, map BAR1, take the three grants; stop the part, reset it (a read of
RESET), require CSR0 to read STOP alone, set SWSTYLE 2 in BCR20 while stopped;
read the chip id from CSR88/89; draw the station address; hand every receive
descriptor to the part; write the init block; mask every cause in CSR3, set
CSR4; point CSR1/CSR2 at the init block; INIT and wait for IDON; STRT and wait
for RXON and TXON; serve. Teardown stops and resets the part before the first
grant goes back, so no DMA lands in pages the broker hands on.

## Failure model

Every wait has a deadline. A part that never reads STOP after the reset, an id
without the code of AMD, an init block never taken, or a part that never starts is
refused with a named reason; the part is stopped and reset and every grant and
the claim go back, last taken first. No entropy for the station address means
the part is never initialised. Bring-up is tried a bounded number of times
(`nonos_libc::bring_up`): exit 2 with no PCnet present, 6 when one never comes
up. A memory error or babble that stops the part shows as `OP_HEALTHCHECK`
failing with `-5`.

## Current implemented surface

- SWSTYLE 2 (32-bit, 16-byte descriptors), 32 receive and 32 transmit slots of
  1536 bytes.
- FCS cut from every received frame; errored, chained, runt and oversized
  frames dropped and their slots recycled.
- Short frames padded with zeros in the buffer to 60 bytes.
- Link, MAC, RX, RX batch and TX over IPC.

## Wire format

Requests use the `NNET` header, version `1`, the shared 20-byte driver
envelope, and a payload length that must match the message exactly. Replies
start with a 4-byte status word: `-22` bad request, `-90` size mismatch, `-11`
nothing received or no free transmit slot, `-5` a dropped frame or a stopped
part.

## State ownership

The capsule owns the control page, both pools, the register grant and the
station address. `net.core` and `net.l2` own Ethernet and ARP.

## Operating rules

- Word access only: a doubleword store to RDP would switch the part to DWIO.
- OWN is stored last on every descriptor, after a release fence.
- Never read the APROM.

## Release target

A signed raw-frame NIC service that takes a DHCP lease through VirtualBox
default adapter and QEMU `pcnet`, protocol-blind.

## Release evidence

`pcnet_proofs` holds the driver to a register-level model of the Am79C970A:
bring-up order, the init block, descriptor ownership, FCS handling, batch
bodies, every refusal path and its cleanup, and DMA confined to the grants.
A boot under QEMU `-device pcnet` and under VirtualBox is that of the project.

## Release checklist

- Signed manifest and kernel mirror present (`driver_pcnet` keys enrolled).
- `pcnet_proofs` passes.
- QEMU `pcnet` and VirtualBox PCnet-FAST III take a DHCP lease.
