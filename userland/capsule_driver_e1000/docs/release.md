# capsule_driver_e1000: the wire format, state, operating rules, release and verification

The wire format of `capsule_driver_e1000`, the state it owns, its operating rules, and what a release must show; part of [capsule_driver_e1000](../README.md).

## Wire format

Requests use the `NE10` capsule header, version `1`, and the shared 20-byte
driver envelope. Replies start with a 4-byte status word. MAC replies carry
6 bytes. Link replies carry 1 byte. RX replies carry a 4-byte frame length
followed by the Ethernet frame. TX requests carry one Ethernet frame bounded
by `MAX_ETHERNET_FRAME`. Stats replies carry twelve little-endian `u32`
values:

```text
STATUS, RCTL, TCTL, RDH, RDT, TDH, TDT,
rx_head, tx_tail, rx_desc_count, tx_desc_count, reserved
```

## State ownership

The capsule owns descriptor rings, packet buffers, MMIO register state, link
snapshot and station address. `net.core` and `net.l2` own protocol
interpretation. The kernel owns only grant records.

## Operating rules

- Keep the service frame-oriented; never add ARP/IP/TCP/UDP branches here.
- Refill RX buffers before exposing receive service as release-grade.
- Treat link-down and RX-empty as normal return states, not kernel events.
- Never retain packet payloads after the reply or TX completion path ends.

## Release target

The finished e1000 capsule is a signed, embedded, spawned raw-frame NIC service
with QEMU and hardware validation coverage. It owns link bring-up, interrupt
recovery, RX/TX ring refill, side-effect-free register telemetry, and frame
delivery to `net.core`. It never grows ARP, IP, sockets, firewall, or capture
policy.

## Release evidence

Release requires QEMU `e1000` frame round trip, link-down behavior, teardown
DMA revocation proof, and one compatible hardware boot with RX/TX counters
moving through `net.core`.

## Release checklist

- Signed manifest and kernel mirror present.
- QEMU e1000 TX/RX validation passes through `net.core`.
- Link state changes are visible over IPC.
- DMA teardown proof shows descriptor and packet buffers are revoked.
- Hardware boot records MAC, link, RX, and TX without kernel packet parsing.

## Real hardware bring-up checklist

What only a boot on real silicon can confirm. The host proofs cover the parsers, the bring-up sequence against a model, and the bounded retry; these do not.

- On a machine without the device: the broker log shows no claim for it and the capsule exits at once with `EXIT_ABSENT` (2); the capsule `no controller present, not started` line needs the Debug capability, which this manifest does not grant, so the kernel prints `[EXIT] <service> status 2: no device present, not started` for it (`src/process/exit/end_note.rs`).
- With the device present but failing (disabled in firmware, or a forced setup error): at most seven claim and release rounds in the broker log over about six seconds, then one `device present, bring-up failed` line naming the last cause (with the Debug capability), and exit `EXIT_GAVE_UP` (6), which the kernel names as `[EXIT] <service> status 6: device present, bring-up failed and was given up`. The capsule holds no core while it waits.
- The 8254x completes CTRL.RST within 50 ms and the EEPROM reload within 20 ms.
- Link comes up (link status reports up) with no interrupt line bound.
- The station address in use is the drawn, locally administered one, not the EEPROM address, and it changes on every boot.
- DHCP completes through the network stack; TX and RX hold up under sustained load with no ring stall.

## Verification

- Build: `make -B nonos-mk-driver-e1000`
- Static gate: `bash nonos-ci/run-static-checks.sh`
- Architecture check: e1000 must remain free of kernel driver imports and use
  broker MMIO/DMA only.
- Handbook: [drivers](../../../docs/drivers/README.md).
- Documentation check: this README is required by CI and must cover authority,
  privacy, current surface, release evidence, non-goals, and verification.
