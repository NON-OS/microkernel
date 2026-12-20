# capsule_driver_vmmouse: the contracts, authority and privacy

This page covers the system calls the capsule makes, the interface it serves, the authority it holds, and its privacy and persistence posture.

## Microkernel contract

- `MkHvBackdoor` for GETVERSION (10), ABSPOINTER_DATA (39),
  ABSPOINTER_STATUS (40) and ABSPOINTER_COMMAND (41). The kernel allows
  those alone, and only on VMware, KVM or QEMU TCG; any other host answers
  `ENODEV`.
- `MkInputEventPost` for each position, button and wheel step. No
  `MkIrqBind`: the driver polls the pointer status every 4 ms.
- No device is claimed: the backdoor is the port of the hypervisor, not a PCI
  function. The kernel spawns the driver only when GETVERSION answers with
  the magic of the backdoor.
- `service:4300:driver.vmmouse0` is held to the kernel alone; nothing calls
  the driver.

## Interface contract

No IPC is served. The driver posts, per packet and in this order:
- `INPUT_KIND_POINTER_ABS` with `x`, `y` from 0 to `INPUT_ABS_MAX` (libc
  `input_abs_scale` from the host 0..0xFFFF), once per new position;
- `INPUT_KIND_POINTER_REL` for a relative packet, with Y down;
- `INPUT_KIND_WHEEL` with a notch away from the user as +1;
- `INPUT_KIND_BUTTON_DOWN`/`UP` for each changed button, 1 left, 2 right,
  3 middle.

## Authority

`IPC`, `Memory`, `Pio`, `InputSource` (`CAPSULE_REQUIRED_CAPS = 0x300018`);
`Debug` optional (`CAPSULE_OPTIONAL_CAPS = 0x100`). No `Driver`,
`DeviceEnum`, `Mmio`, `Dma`, `Irq`, `Network` or `FileSystem`.

```text
allowed:   the backdoor calls of the absolute pointer; posting pointer input
forbidden: the RPC channel of the backdoor (guest info, tools version, clipboard,
           display hints), host time, any other backdoor command
```

## Privacy and persistence

The host learns that the guest enabled the absolute pointer and asked for
absolute positions, and nothing else. The kernel refuses the RPC channel,
so no guest name, tools version, clipboard or other data reaches the host.
Every host reply is bounded before use: at most 16 packets a look, only a
queue of whole four-word packets, and positions scaled into the shared
range. Nothing is stored.
