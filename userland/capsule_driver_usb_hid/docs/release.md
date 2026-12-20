# capsule_driver_usb_hid: wire, state and release

This page covers the wire format, the state the capsule owns, its operating
rules, its release target, the release evidence and the release checklist.

## Wire format

Requests use the `NUHI` capsule header, version `1`, and the shared 20-byte
driver envelope. Replies begin with a 4-byte signed status word.

`OP_PROBE_CONFIG` returns a 32-bit binding count followed by 8-byte binding
records:

```text
kind, interface_number, endpoint_address, interval, max_packet_size_le16, pad[2]
```

`OP_GET_STATE` returns 48 bytes: configurations probed, keyboard and mouse
reports read (u64 each), 8 zero bytes where the removed queue depths were,
then the key and pointer posts the input ring refused (u64 each).

## State ownership

The capsule owns the bound endpoints and, for each, its own interface state:
the keys its last report held, its modifiers and Caps Lock, the key it
repeats, and its buttons; and diagnostic counters. A report from one device
never changes the state of another. `input_router` and the compositor own routing,
focus, cursor position, acceleration, gestures, and delivery.

## Operating rules

- Do not add MMIO, PIO, IRQ, DMA, or device-enumeration authority here.
- Do not parse HID reports in the kernel.
- Do not persist keys, movement, descriptor bytes, or USB identity strings.
- Keep endpoint scheduling in `driver.xhci0`.
- Keep focus, cursor, and gesture policy above this capsule.

## Release target

The finished USB HID path is a signed class-driver chain:

```text
driver.xhci0 -> driver.usb_hid0 -> kernel input ring -> input_router -> compositor
```

Interrupt endpoint configuration and polling are in place; what is left is a
boot that shows them on real devices.

## Release evidence

Release evidence requires a QEMU `qemu-xhci` boot with a USB keyboard and USB
pointer device, descriptor classification on serial, key presses, releases and
mouse motion reaching the input ring, malformed-descriptor rejection, and no grant requests
outside `IPC | Memory | InputSource`.

The host proofs (`userland/usb_proofs`) cover the descriptor walk, the binding
rules and the report decodes. No boot log for this driver is committed.

## Release checklist

- Capsule builds with zero warnings.
- Static gates confirm README, capability boundary, and matrix row.
- Kernel profile `microkernel-driver-usb-hid` resolves with the capsule client.
- Descriptor parser rejects malformed lengths and oversized payloads.
- Hostile report descriptors are refused whole and their interfaces left
  unbound.
- QEMU xHCI live interrupt-report validation passes.
