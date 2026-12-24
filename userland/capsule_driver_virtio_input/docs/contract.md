# capsule_driver_virtio_input: contracts and authority

This page covers what the driver asks of the microkernel, what it posts,
the authority it holds and what it keeps.

## Microkernel contract

Discovery reads at most 128 records and keeps every PCI function 1af4:1052, in device-table order ([`userland/capsule_driver_virtio_input/src/discover.rs:23`](../src/discover.rs#L23 "MAX_DEVICES"), [`userland/capsule_driver_virtio_input/src/discover.rs:48-50`](../src/discover.rs#L48-L50 "is_match")). The id has no transitional form: 0x1040 plus device type 18 ([`userland/capsule_driver_virtio_input/src/constants/pci.rs:18-19`](../src/constants/pci.rs#L18-L19 "VIRTIO_INPUT_DEVICE_ID")).
The kernel spawns it only when the inventory holds an `InputVirtio` function, 1af4:1052 of PCI class 09h ([`src/userspace/init/spawn_plan/vm/input.rs:26-39`](../../../src/userspace/init/spawn_plan/vm/input.rs#L26-L39 "InputVirtio"), [`src/hardware/inventory/classify.rs:49`](../../../src/hardware/inventory/classify.rs#L49 "InputVirtio")), as `driver.virtio_input0` on service port 4278, reply port 4279 ([`src/hardware/virtio_input_capsule/spawn.rs:35-38`](../../../src/hardware/virtio_input_capsule/spawn.rs#L35-L38 "SERVICE_PORT")). The endpoint is held to the kernel alone ([`src/services/registry/held_table.rs:37`](../../../src/services/registry/held_table.rs#L37 "driver.virtio_input0")); the broker scopes its claims to 1af4:1052 ([`src/hardware/broker/scope_table.rs:70`](../../../src/hardware/broker/scope_table.rs#L70 "driver.virtio_input0")).

`IPC`, `Memory`, `Driver`, `DeviceEnum`, `Mmio`, `Dma` and `InputSource` ([`src/hardware/virtio_input_capsule/spawn.rs:55-62`](../../../src/hardware/virtio_input_capsule/spawn.rs#L55-L62 "InputSource")), `CAPSULE_REQUIRED_CAPS = 0x2B8018`; `Debug` optional, `CAPSULE_OPTIONAL_CAPS = 0x100` ([`tools/nix/capsules.json:3172-3173`](../../../tools/nix/capsules.json#L3172-L3173 "required_caps")). No `Irq`, `Pio`, `Network` or `Crypto`.

## Interface contract

The one store it reads is the keyboard layout, at most once a second on a key press ([`userland/capsule_driver_virtio_input/src/keyboard/active.rs:31-32`](../src/keyboard/active.rs#L31-L32 "KeyboardLayout")). It serves no IPC ops.

| Linux event | NONOS event |
|---|---|
| `EV_ABS` `ABS_X`/`ABS_Y`, then `SYN_REPORT` | `INPUT_KIND_POINTER_ABS`, x and y scaled from the axis range into 0..`INPUT_ABS_MAX` |
| `EV_REL` `REL_X`/`REL_Y` | `INPUT_KIND_POINTER_REL`, summed per report |
| `EV_REL` `REL_WHEEL`, `BTN_GEAR_UP`/`DOWN` | `INPUT_KIND_WHEEL`, delta_y +1 up |
| `BTN_LEFT`/`RIGHT`/`MIDDLE`/`SIDE`/`EXTRA` | `INPUT_KIND_BUTTON_DOWN`/`UP`, buttons 1 to 5 |
| `EV_KEY` below `BTN_MISC` | `INPUT_KIND_KEY_DOWN`/`UP`, the code the PS/2 driver posts for the same key |

Sources: the report ([`userland/capsule_driver_virtio_input/src/events/report.rs:39-60`](../src/events/report.rs#L39-L60 "SYN_DROPPED")), scaling, with an axis that gave no range taken as already 0..`INPUT_ABS_MAX` ([`userland/capsule_driver_virtio_input/src/events/gather.rs:28-38`](../src/events/gather.rs#L28-L38 "input_abs_scale")), buttons and gears ([`userland/capsule_driver_virtio_input/src/events/buttons.rs:25-45`](../src/events/buttons.rs#L25-L45 "gear_step")).
A report posts its position, then motion, wheel and buttons in order, so a click lands where the pointer went ([`userland/capsule_driver_virtio_input/src/events/post_pointer.rs:30-44`](../src/events/post_pointer.rs#L30-L44 "post_pointer")). At most 8 button changes are kept per report ([`userland/capsule_driver_virtio_input/src/events/pointer.rs:21`](../src/events/pointer.rs#L21 "MAX_BUTTONS")). `SYN_DROPPED` throws the gathered report away. A post the ring refuses is dropped.

Keys resolve through the active layout as the PS/2 driver resolves them: Linux codes 1 to 88 in three tables, the rest extended ([`userland/capsule_driver_virtio_input/src/keyboard/codes/mod.rs:27-34`](../src/keyboard/codes/mod.rs#L27-L34 "keycode_for")); keypad keys (71 to 83, 98) keep their code under every layout ([`userland/capsule_driver_virtio_input/src/keyboard/codes/mod.rs:38-40`](../src/keyboard/codes/mod.rs#L38-L40 "is_keypad")).
Ctrl+Alt+Space cycles the layout and is consumed; mute and power act once per press; a release carries the code its press went down with ([`userland/capsule_driver_virtio_input/src/keyboard/state.rs:39-68`](../src/keyboard/state.rs#L39-L68 "KEYCODE_POWER"), [`userland/capsule_driver_virtio_input/src/keyboard/publish.rs:35-43`](../src/keyboard/publish.rs#L35-L43 "release_first")).

## Authority

```text
allowed:   virtio-input claims, their regions, one DMA page each, posting input events
forbidden: draining the input ring, reaching any capsule but the policy store, kernel drivers
```

## Privacy and persistence

Events are posted and forgotten: nothing is logged or kept beyond the keys held down at the moment and the report being gathered.
