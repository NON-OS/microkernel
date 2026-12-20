# capsule_driver_gpio: contracts, authority, lifecycle and failures

This page covers what the capsule asks of the microkernel, the interface it
serves, the authority it holds, what it keeps, and how it runs and fails.

## Microkernel contract

The manifest grants `IPC`, `Memory`, `DeviceEnum`, `Driver`, `Mmio`, and
`Irq`:

```text
CAPSULE_REQUIRED_CAPS = 0x78018
```

The capsule reaches hardware only through `MkDeviceList`, `MkDeviceClaim`,
`MkMmioMap` and `MkIrqBind`/`MkIrqPoll`/`MkIrqWait`/`MkIrqAck`, and names
ACPI devices through `MkAcpiDeviceName` (a look: the controller `_HID`, a
platform bus controller path). The interrupt of each controller is bound,
sensed as its `_CRS` says; a controller is read when its line fires. One
whose line does not bind is read every 5 ms instead.

## Interface contract

| Operation | Input | Output |
|---|---|---|
| `EVENTS` (1) | device key u64: 1 << 63 \| the broker device id of the bus controller, PCI or platform alike (the last field of SERIAL) | count u8, then (controller `_UID` u16, pin u16) each |
| `WRITE` (2) | controller u16, pin u16, level u8 | status |
| `REARM` (3) | controller u16, pin u16 | status |

Every answer about a device is given only to a sender holding it, asked of
the HOLDER of capsule_acpi (21), which is the claim test of the kernel. A pin that
storms (more than 500 events in a second) is masked alone and said once; its
the holder of the device re-arms it.

## Authority

The capsule may enumerate devices, claim the ACPI GPIO controllers, map
their windows and bind their interrupts. It has no DMA, PIO, filesystem, network, display,
credential, or input focus authority. Its sealed trust files come from the signing step of the project; the kernel embeds it only with
`nonos-capsule-driver-gpio`, which no profile turns on yet.

## Privacy and persistence

The capsule keeps no input history: the events of a device wait in a queue of at
most 64 per device, the oldest dropped first, and are gone once its holder
drains them. Nothing is written to storage.

## Runtime lifecycle

At start the capsule lists the devices of the broker, claims every ACPI GPIO
controller record and maps its windows, arms the pins firmware names, then
serves one loop: a request answered when one arrives within 5 ms, then every
the pending pins of controller taken apart. Claims and maps go back to the kernel
when the capsule exits.

## Failure model

With no GPIO controller in the device list the capsule logs one line and
exits `EXIT_ABSENT` (2). A controller another capsule holds, or whose windows
do not map, is said and passed over, its claim given back. A pin the register
model cannot place, or whose trigger it cannot honour, is said and left
unarmed. A pin that storms is masked alone. When capsule_acpi does not answer,
`_AEI` pins are not armed and holder tests fail closed (refused).
