# capsule_driver_xhci: wire, state, rules and release

The wire format, the state the driver owns, its operating rules and the release gates.

## Wire format

Requests use the `NXHC` capsule header, version `1`, and the shared 20-byte
driver envelope. Replies begin with a 4-byte status word. Controller status
returns 56 bytes. Port status returns a count plus 8-byte port records.
Enable Slot returns a 4-byte payload whose first byte is the slot id. Disable
Slot takes a 1-byte request payload containing the slot id and returns only the
status word. Address Device takes `[slot_id, root_port]` and returns eight
bytes: slot, port, xHCI speed id, reserved, little-endian EP0 max packet size,
and reserved padding. Address Routed takes `[slot_id, root_port, speed,
route_le32, tt_hub_slot, tt_port]` and replies the same; Configure Hub takes
`[slot_id, ports, think_time, mtt]`. Device Descriptor takes `[slot_id]` and
returns the USB device descriptor bytes exactly as read from EP0, no more than
the device sent. Configuration Descriptor takes `[slot_id, index, len_lo,
len_hi]`, accepts any index, caps length at 4096 bytes, and prefixes the reply
body with the byte count the device sent. Alloc Transfer Ring takes `[slot_id,
ep_address, wMaxPacketSize_le16, bInterval, ss_burst]`, `ss_burst` being the
The bMaxBurst of SuperSpeed Endpoint Companion (0 below SuperSpeed).

## State ownership

The capsule owns MMIO mapping, IRQ grant, DCBAA, scratchpads, command ring,
event ring, ERST, port state snapshot, enabled-slot table, and controller
command state. USB class capsules own device-class policy.

## Operating rules

- Do not parse HID, hub, mass-storage, audio, or CDC descriptors here.
- Keep descriptor parsing out of the kernel.
- Bound controller-reported port lists.
- Pair every successful Enable Slot with Disable Slot if Address Device or
  descriptor fetch fails.
- Roll back DMA, IRQ, MMIO, and claim grants on setup failure.

## Release target

The finished xHCI capsule is a signed USB host-controller service with slot
enable/disable, Address Device, endpoint-zero control transfers, event processing,
port-change handling, reset recovery, and class-capsule handoff. It owns the
controller mechanics only; HID, storage, audio, CDC, and hub policy stay in
separate USB class capsules.

## Release evidence

Release requires QEMU `qemu-xhci` validation, No-op completion proof, Enable Slot
/ Disable Slot proof, port-change proof, endpoint-zero GetDescriptor validation,
teardown DMA revocation, and class capsule handoff tests.

## Release checklist

- Signed manifest and kernel mirror present.
- QEMU xHCI No-op validation passes.
- Slot enable/disable, port-change, and GetDescriptor validation pass.
- Teardown proof shows DMA/IRQ/MMIO/device claim revocation.
- HID or mass-storage class capsule handoff is proven over IPC.
