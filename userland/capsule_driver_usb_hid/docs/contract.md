# capsule_driver_usb_hid: contracts and authority

This page covers what the kernel grants the capsule, the interface it serves,
its authority and what it keeps.

## Microkernel contract

The manifest grants `IPC`, `Memory` and `InputSource`:

```text
CAPSULE_REQUIRED_CAPS = 0x200018
```

`InputSource` admits `MkInputEventPost`. The consumer gate of the kernel for
`MkInputEventDrain` and `MkInputEventWait` also accepts `InputSource`, so this
capsule could drain the keystroke ring as `input_router` does; nothing in its
code calls those.

The capsule finds the controller with `MkServiceLookup` and reaches it with
`MkIpcCall`. Its own service receives requests with `MkIpcRecvFrom` and
replies with `MkIpcSendToPid`. It does not call `MkDeviceList`,
`MkDeviceClaim`, `MkMmioMap`, `MkIrqBind`, `MkDmaMap`, or `MkPioGrant`.

No capsule may send to `driver.usb_hid0`: the kernel holds the endpoint to an
empty list (`src/services/registry/held.rs`), and the service loop drops a
message from sender 0, which every kernel send is. The service has no op
that feeds a report in or reads a key back out: the ops that did (0x0003 to
0x0006) are gone, answered `E_BAD_OP` without a body and `E_INVAL` with one,
as any unknown op is, so the endpoint is no keystroke injection or readback
path whoever comes to hold it. The kernel mirror
(`src/userspace/capsule_driver_usb_hid`) embeds and spawns the capsule and
keeps a client for health and state readback only.

## Interface contract

| Operation | Input | Output |
|---|---|---|
| `OP_HEALTHCHECK` | none | status |
| `OP_PROBE_CONFIG` | raw USB configuration descriptor | HID bindings |
| `OP_GET_STATE` | none | counters |

`OP_PROBE_CONFIG` validates the descriptor header, walks variable-length USB
descriptor records, and returns every HID interface with an interrupt IN
endpoint: kind 1 and 2 are boot keyboards and mice, kind 3 one in report
protocol, which the driver binds only if its report descriptor is understood.
It does not infer policy from manufacturer, product, or serial strings.

## Authority

The capsule has no hardware authority. Its capability mask is `0x200018`,
which is `IPC | Memory | InputSource`. It cannot enumerate PCI devices, claim
USB controllers, map registers, bind interrupts, allocate DMA, or touch I/O
ports.

```text
allowed:   descriptor parsing, report decoding, input-ring posts, IPC
forbidden: controller ownership, input routing, focus policy, persistence
```

## Privacy and persistence

The capsule keeps no key or pointer event: each is posted to the kernel input
ring and dropped. It used to keep the first 64 key events, with
their ASCII bytes, in a queue only the removed poll op drained, so the boot
password stayed in its heap. What it keeps per bound interface is the keys
and buttons down now and the key repeating, and counters. It does not
persist keystrokes, mouse movement, USB topology, serial numbers, product
strings, or descriptor snapshots.
