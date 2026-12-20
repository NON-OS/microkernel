# capsule_driver_rtl8169: wire, state, release and real hardware

This page covers the wire format, the state the capsule owns, its operating
rules, its release target, the release evidence, the release checklist and
what only a boot on real hardware can confirm.

## Wire format

Requests use the `NR69` capsule header, version `1`, and the shared 20-byte
driver envelope. Replies begin with a 4-byte status word. MAC replies carry
6 bytes. Link replies carry 1 byte. RX replies carry length plus frame bytes.
TX requests carry one Ethernet frame bounded by `MAX_ETHERNET_FRAME`.
`OP_STATS` returns twelve little-endian `u32` fields:
`CMD`, `PHY_STATUS`, `ISR`, `IMR`, `RX_CONFIG`, `TX_CONFIG`, `RMS`, `rx_cur`,
`tx_cur`, `rx_desc_count`, `tx_desc_count`, and `reserved`.

## State ownership

The capsule owns MMIO mapping, DMA descriptor rings, packet buffers,
station address, link state, and TX/RX device state. `net.core`, `net.l2` and
higher capsules own all protocol interpretation.

## Operating rules

- Keep RTL8169 MMIO-only; do not request PIO grants.
- Keep payload retention bounded to RX/TX service paths.
- Report link-down and RX-empty as ordinary states.
- Do not add IP, socket, or firewall logic to the driver.

## Release target

The finished RTL8169 capsule is a signed gigabit raw-frame service with MMIO
register ownership, DMA descriptor lifecycle, interrupt recovery, link/MAC
reporting, side-effect-free telemetry, and frame delivery to `net.core`.
Promotion requires QEMU validation and compatible hardware proof.

## Release evidence

Release requires RTL8169-compatible hardware proof, emulator validation where
available, `net.core` frame round trip, teardown grant proof, and link-change
behavior.

## Release checklist

- Signed manifest and kernel mirror present.
- Compatible hardware boot proves MAC/link/TX/RX.
- `net.core` frame round trip passes.
- Teardown proof shows MMIO/DMA/device claim revocation.
- Static gate confirms no PIO use.

## Real hardware bring-up checklist

What only a boot on real silicon can confirm. The host proofs cover the parsers, the bring-up sequence against a model, and the bounded retry; these do not.

- On a machine without the device: the broker log shows no claim for it and the capsule exits at once with `EXIT_ABSENT` (2); the capsule `no controller present, not started` line needs the Debug capability, which only a `capsule-serial-debug` build grants, so otherwise the kernel prints `[EXIT] <service> status 2: no device present, not started` for it (`src/process/exit/end_note.rs`).
- With the device present but failing (disabled in firmware, or a forced setup error): at most seven claim and release rounds in the broker log over about six seconds, then one `device present, bring-up failed` line naming the last cause (with the Debug capability), and exit `EXIT_GAVE_UP` (6), which the kernel names as `[EXIT] <service> status 6: device present, bring-up failed and was given up`. The capsule holds no core while it waits.
- The reset bit self-clears; TE and RE take before RxConfig and TxConfig on the real 8168/8169 variant.
- The station address in use is the drawn one and changes on every boot.
- ISR latches with IMR left at zero (no line is bound).
- DHCP completes; TX and RX hold up under load.
