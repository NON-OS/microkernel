# capsule_driver_tulip: surface, wire, operation and release

What the capsule implements today, its wire format, state ownership,
operating rules, release target and evidence, checklists and verification.

## Current implemented surface

- 16-byte descriptors in ring mode, 32 receive and 32 transmit slots of 1536
  bytes, buffer 1 only.
- FCS cut from every received frame; errored, split, runt and oversized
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

- Longword access only, CSR `n` at `n * 8`.
- OWN is stored last on every descriptor, after a release fence.
- CSR6 is written whole: out of reset the part of QEMU has promiscuous mode set.
- Never read the serial ROM.

## Release target

A signed raw-frame NIC service that takes a DHCP lease through Hyper-V
legacy network adapter and QEMU `tulip`, protocol-blind.

## Release evidence

`tulip_proofs` holds the driver to a register-level model of the 21x4x:
the reset, the processes, the setup frame and the filter it loads, descriptor
ownership and end-of-ring, a receive process suspended and woken, FCS
handling, batch bodies, every refusal path and its cleanup, and DMA confined
to the grants. A boot under Hyper-V and QEMU `-device tulip` is that of the project.

## Release checklist

- Signed manifest and kernel mirror present (`driver_tulip` keys enrolled).
- `tulip_proofs` passes.
- Hyper-V legacy network adapter and QEMU `tulip` take a DHCP lease.

## Verification

- Build: `make -B nonos-mk-driver-tulip`
- Proofs: `cd userland/tulip_proofs && cargo test --release`
- Static gate: `bash nonos-ci/run-static-checks.sh`
