# capsule_driver_rtl8139: wire, operation and release

The wire format, state ownership, operating rules, release target and
evidence, checklists and verification.

## Wire format

Requests use the `NR89` capsule header, version `1`, and the shared 20-byte
driver envelope. Replies begin with a 4-byte status word. MAC replies carry
6 bytes. Link replies carry 1 byte. RX replies carry length plus frame bytes.
TX requests carry one Ethernet frame bounded by `MAX_ETHERNET_FRAME`.
`OP_STATS` returns twelve little-endian `u32` fields:
`CMD`, `MSR`, `ISR`, `RCR`, `TCR`, `CAPR`, `TXSTATUS0..3`, `rx_offset`,
and `tx_cur`.

## State ownership

The capsule owns the PIO grant, DMA packet buffers, station address, link
state, and TX/RX device state. Network protocol capsules own every byte above
the Ethernet frame boundary.

## Operating rules

- Keep RTL8139 as PIO-only; do not add MMIO grants.
- Keep all port access broker-mediated.
- Never persist packet payloads.
- Report RX-empty, link-down, and TX fault explicitly.

## Release target

The finished RTL8139 capsule is a signed raw-frame NIC service with port-BAR
PIO access through the broker, RX/TX buffer management, interrupt recovery,
link/MAC reporting, side-effect-free telemetry, and frame delivery to `net.core`.
It must pass QEMU and hardware validation before being promoted beyond build-only.

## Release evidence

Release requires QEMU `rtl8139` round trip, broker PIO proof, RX/TX validation
through `net.core`, teardown grant proof, and one compatible hardware boot.

## Release checklist

- Signed manifest and kernel mirror present.
- QEMU RTL8139 TX/RX validation passes through `net.core`.
- PIO gate proves no inline port assembly.
- Teardown proof shows PIO/DMA/device claim revocation.
- Hardware boot records link, MAC, RX, and TX behavior.

## Real hardware bring-up checklist

What only a boot on real silicon can confirm. The host proofs cover the parsers, the bring-up sequence against a model, and the bounded retry; these do not.

- On a machine without the device: the broker log shows no claim for it and the capsule exits at once with `EXIT_ABSENT` (2); the capsule `no controller present, not started` line needs the Debug capability, which this manifest does not grant, so the kernel prints `[EXIT] <service> status 2: no device present, not started` for it (`src/process/exit/end_note.rs`).
- With the device present but failing (disabled in firmware, or a forced setup error): at most seven claim and release rounds in the broker log over about six seconds, then one `device present, bring-up failed` line naming the last cause (with the Debug capability), and exit `EXIT_GAVE_UP` (6), which the kernel names as `[EXIT] <service> status 6: device present, bring-up failed and was given up`. The capsule holds no core while it waits.
- The port grant reaches the part; the reset bit self-clears.
- The station address in use is the drawn one and changes on every boot.
- A frame that crosses the end of the receive ring is read whole (from the slack after the ring, with RCR.WRAP set).
- After a FIFO overrun, receive restarts and keeps going.
- DHCP completes; TX and RX hold up under load.

## Verification

- Build: `make -B nonos-mk-driver-rtl8139`
- Static gate: `bash nonos-ci/run-static-checks.sh`
- Architecture check: RTL8139 must not map MMIO and must use broker PIO
  wrappers rather than inline assembly.
- Documentation check: this README is part of CI driver-capsule contract.
- Handbook: [drivers](../../../docs/drivers/README.md).
