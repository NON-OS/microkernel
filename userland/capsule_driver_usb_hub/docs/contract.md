# capsule_driver_usb_hub: contracts and lifecycle

This page covers the microkernel contract, the interface contract,
authority, the current implemented surface, the wire format, state
ownership, operating rules, privacy and persistence, the runtime lifecycle,
and the failure model.

## Microkernel contract

- `MkServiceLookup` finds each USB host; every request to a device is an
  IPC call to its host.
- `MkIpcRecvFrom` serves `service:4516:driver.usb_hub0`; `MkIpcReply`
  answers.
- `MkIdleMs` and `MkUptimeMs` for port resets and debounce; `MkMmap` for
  the heap.
- `MkDebug` for the `[usb-hub]` lines, when Debug is granted.

## Interface contract

- `HEALTHCHECK` (1): 0. Any other op: -22.

The work of the walker is all on the host wire: OP_PORT_STATUS, ENABLE_SLOT,
DISABLE_SLOT, ADDRESS_DEVICE (root ports), CONTROL_TRANSFER,
ALLOC_TRANSFER_RING (a hub status endpoint), OP_ADDRESS_ROUTED (0x20),
OP_CONFIGURE_HUB (0x21) and OP_PARK (0x22).

## Authority

`CAPSULE_REQUIRED_CAPS = 0x18`: IPC, Memory. `CAPSULE_OPTIONAL_CAPS =
0x100`: Debug, in a serial-debug build only, for the log lines. No Driver,
DeviceEnum, Mmio, Irq, Dma or Pio: it reaches devices only through a host.

## Current implemented surface

- Hubs on root ports and up to five tiers below them, USB 2 and SuperSpeed
  (`SET_HUB_DEPTH`).
- A root port holding anything but a hub is given back at once and left
  alone until it empties or changes.
- A port that fails three times is left alone until its device leaves.
- A device that leaves its hub port: its slot is given back, and the host
  tells its claimant as a root-port detach does. A hub that leaves takes
  every device below it along.

## Wire format

The host wire: a 20-byte header (`NXHC`, version 1, op, flags, request id,
payload length), then the body. The payload of a reply starts with a 4-byte
status.

## State ownership

The capsule owns the hubs it brought up and the slots of the children it
parked, until each is claimed (the claimant from then on) or gone.

## Operating rules

No device access but through a host. The status endpoint of a hub is claimed,
so no class driver takes the hub, but it is not read: each pass reads the
ports.

## Privacy and persistence

Nothing is kept past the process: the hubs and tries held in memory.

## Runtime lifecycle

Spawned once, after the USB hosts. It looks the hosts up for about two
seconds and leaves if there is none. Otherwise it walks every 250 ms and
answers its inbox in between.

## Failure model

A hub that cannot be brought up is given back. A child whose reset,
address or park fails is retried up to three times. A host that stops
answering keeps its hubs held until the next pass reads its ports.
