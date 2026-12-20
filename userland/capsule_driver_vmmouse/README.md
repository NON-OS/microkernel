# capsule_driver_vmmouse

## Role

`capsule_driver_vmmouse` drives the VMware absolute pointer (vmmouse):
those of VMware, and QEMU on its default PC machines through the vmport device.
With it on, the pointer of the guest follows the host without a capture. It
reaches the pointer through the backdoor calls the kernel allows for it
alone, and posts the host pointer position, buttons and wheel onto the
kernel input ring in the shared absolute range.

```text
host pointer --backdoor (MkHvBackdoor)--> driver.vmmouse0 --POINTER_ABS, BUTTON_*, WHEEL--> kernel ring --> input_router
```

## Parts

- [The microkernel and interface contracts, authority, privacy and persistence](docs/contract.md)
- [The runtime lifecycle, failures, the implemented surface, the wire, state and operating rules](docs/runtime.md)
- [Release target, evidence, checklist and verification](docs/release.md)

## Explicit non-goals today

No RPC channel (no tools version, guest info, display hints, clipboard or
shared folders), no host time, no interrupts (the PS/2 IRQ the host raises
for each packet is left to the PS/2 driver), no relative mode request.
