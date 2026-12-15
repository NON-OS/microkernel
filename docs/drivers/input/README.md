# Input drivers

How a key press, a mouse movement or a touch on the touchpad reaches an
application in NONOS 0.9.2, and which driver handles which device. Keyboard
layouts and what is not there are in [Input: layouts and limits](layouts.md),
and how it is checked in [Input: how it is checked](checks.md).

## Which driver handles what

| Device | Driver | Service | Page |
|---|---|---|---|
| Keyboard, mouse or touchpad on the i8042 (PS/2) controller | `capsule_driver_ps2_input` | `driver.ps2_kbd0` | [PS/2 keyboard and mouse](ps2.md) |
| HID-over-I2C touchpad on an Intel LPSS or AMD I2C controller | `capsule_driver_i2c_hid` over `capsule_driver_i2c_pci` | `driver.i2c_hid0`, `driver.i2c_pci0` | [I2C-HID touchpads](i2c-hid.md) |
| USB keyboard, mouse or tablet behind an xHCI controller | `capsule_driver_usb_hid` | `driver.usb_hid0` | [USB keyboards and mice](../usb/hid.md) |

In a virtual machine the absolute pointer comes from `capsule_driver_vmmdev`
(VirtualBox mouse integration) or `capsule_driver_vmmouse` (the VMware and
QEMU vmmouse). Each switches the host into absolute mode last in its
bring-up and has no way to switch it back if the capsule dies: the kernel
runs no driver code at a capsule exit, and neither device offers a reset
the broker could use. The host PS/2 pointer then stays still until the VM
is reset or the driver starts again (each driver README, Failure model).

Each driver is its own [capsule](../../overview/glossary-boot-root-record.md#capsule) in ring 3,
and none of them decides which window gets the input. Only the PS/2 driver holds
grants from the [hardware broker](../../overview/glossary-hardware-broker.md#hardware-broker)
itself. The USB HID driver holds IPC, Memory and InputSource alone and asks
`driver.xhci0` for its transfers (`CAPSULE_REQUIRED_CAPS`,
[`userland/capsule_driver_usb_hid/Capsule.mk:15`](../../../userland/capsule_driver_usb_hid/Capsule.mk#L15 "CAPSULE_REQUIRED_CAPS")); the touchpad driver does the
same through `driver.i2c_pci0`.

## The path of one event

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart LR
  PS2[driver.ps2_kbd0] --> RING[kernel input ring]
  USB[driver.usb_hid0] --> RING
  I2C[driver.i2c_hid0] --> RING
  RING --> ROUTER[input_router]
  ROUTER -->|which window| WM[wm]
  ROUTER -->|cursor| COMP[compositor]
  ROUTER --> APP[focused app]
  ROUTER --> SHELL[desktop_shell]
```

A driver decodes what its device sends and posts each key, motion, wheel or
button event to the kernel input ring with `MkInputEventPost`
([`src/syscall/contract/cap_table/mk_surface.rs:40`](../../../src/syscall/contract/cap_table/mk_surface.rs#L40 "MkInputEventPost")). The kernel admits that call
only from a capsule holding the `InputSource`
[capability](../../overview/glossary-boot-root-record.md#capability) (`can_input_source`,
[`src/capabilities/token/types/authority_broker.rs:60-63`](../../../src/capabilities/token/types/authority_broker.rs#L60-L63 "can_input_source")). Draining the ring, or
sleeping until it has events, needs `InputConsumer`, which only `input_router`
holds; neither `Irq` nor `Admin` stands in for either (`can_input_consumer`,
[`src/capabilities/token/types/authority_broker.rs:64-67`](../../../src/capabilities/token/types/authority_broker.rs#L64-L67 "can_input_consumer")).

The ring holds 1024 events (`INPUT_RING_CAP`,
[`src/kernel_core/surface_registry/types.rs:20`](../../../src/kernel_core/surface_registry/types.rs#L20 "INPUT_RING_CAP")). When it is full, `push` drops
the new event and counts it rather than wait
(`src/kernel_core/surface_registry/input_ring/post.rs:54-62`).

`input_router` drains the ring. It takes up to 32 events a pass (`MAX_BATCH`,
[`userland/capsule_input_router/src/sources/kernel_ring.rs:26`](../../../userland/capsule_input_router/src/sources/kernel_ring.rs#L26 "MAX_BATCH")) and parks for at
most 8 ms when the ring is empty (`INPUT_WAIT_MS`,
[`userland/capsule_input_router/src/server/runner.rs:35`](../../../userland/capsule_input_router/src/server/runner.rs#L35 "INPUT_WAIT_MS")).

Where the router sends each event, the keys it keeps from the focused window,
and what no input driver keeps: [Input: routing and privacy](routing.md).

## See also

- [Drivers](../README.md)
- [Input: routing and privacy](routing.md)
- [Input: layouts and limits](layouts.md)
- [Input: how it is checked](checks.md)
- [PS/2 keyboard and mouse](ps2.md)
- [PS/2 keys](ps2-input.md)
- [PS/2 pointer](ps2-pointer.md)
- [I2C-HID touchpads](i2c-hid.md)
- [USB keyboards and mice](../usb/hid.md)
- [Keyboard layouts](../../using/keyboard-layouts.md)
- [Hardware broker](../../kernel/hardware-broker.md)
- [Support matrix](../../hardware/MATRIX.md)
- [Reporting a machine](../../hardware/report.md)
