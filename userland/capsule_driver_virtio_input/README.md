# capsule_driver_virtio_input

## Role

`capsule_driver_virtio_input` drives virtio-input (PCI 1af4:1052): QEMU `virtio-tablet-pci`, `virtio-keyboard-pci` and `virtio-mouse-pci`, every function it finds, up to four ([`userland/capsule_driver_virtio_input/src/constants/pci.rs:17-22`](src/constants/pci.rs#L17-L22 "MAX_INPUTS")).
The tablet is what lets the pointer follow the host mouse without capturing it. Linux input events become NONOS input events on the kernel input ring, which the input router reads.

```text
virtio-input (tablet / keyboard / mouse)
    |
    | event queue DMA (struct virtio_input_event)
    v
driver.virtio_input0 --MkInputEventPost--> kernel input ring --> input_router
```

## Devices, spawn and authority

Discovery reads at most 128 records and keeps every PCI function 1af4:1052, in device-table order ([`userland/capsule_driver_virtio_input/src/discover.rs:23`](src/discover.rs#L23 "MAX_DEVICES"), [`userland/capsule_driver_virtio_input/src/discover.rs:48-50`](src/discover.rs#L48-L50 "is_match")). The id has no transitional form: 0x1040 plus device type 18 ([`userland/capsule_driver_virtio_input/src/constants/pci.rs:18-19`](src/constants/pci.rs#L18-L19 "VIRTIO_INPUT_DEVICE_ID")).
The kernel spawns it only when the inventory holds an `InputVirtio` function, 1af4:1052 of PCI class 09h ([`src/userspace/init/spawn_plan/vm/input.rs:26-39`](../../src/userspace/init/spawn_plan/vm/input.rs#L26-L39 "InputVirtio"), [`src/hardware/inventory/classify.rs:49`](../../src/hardware/inventory/classify.rs#L49 "InputVirtio")), as `driver.virtio_input0` on service port 4278, reply port 4279 ([`src/hardware/virtio_input_capsule/spawn.rs:35-38`](../../src/hardware/virtio_input_capsule/spawn.rs#L35-L38 "SERVICE_PORT")). The endpoint is held to the kernel alone ([`src/services/registry/held_table.rs:35`](../../src/services/registry/held_table.rs#L35 "driver.virtio_input0")); the broker scopes its claims to 1af4:1052 ([`src/hardware/broker/scope_table.rs:70`](../../src/hardware/broker/scope_table.rs#L70 "driver.virtio_input0")).

`IPC`, `Memory`, `Driver`, `DeviceEnum`, `Mmio`, `Dma` and `InputSource` ([`src/hardware/virtio_input_capsule/spawn.rs:55-62`](../../src/hardware/virtio_input_capsule/spawn.rs#L55-L62 "InputSource")), `CAPSULE_REQUIRED_CAPS = 0x2B8018`; `Debug` optional, `CAPSULE_OPTIONAL_CAPS = 0x100` ([`tools/nix/capsules.json:3172-3173`](../../tools/nix/capsules.json#L3172-L3173 "required_caps")). No `Irq`, `Pio`, `Network` or `Crypto`.

```text
allowed:   virtio-input claims, their regions, one DMA page each, posting input events
forbidden: draining the input ring, reaching any capsule but the policy store, kernel drivers
```

The one store it reads is the keyboard layout, at most once a second on a key press ([`userland/capsule_driver_virtio_input/src/keyboard/active.rs:31-32`](src/keyboard/active.rs#L31-L32 "KeyboardLayout")). It serves no IPC ops.

## Bring-up per function, in order

1. `MkDeviceClaim`; `MkPciConfigWrite` with memory decode and the legacy pin off ([`userland/capsule_driver_virtio_input/src/setup/sequence.rs:32-37`](src/setup/sequence.rs#L32-L37 "pci::DECODE"), [`userland/capsule_driver_virtio_input/src/setup/pci.rs:31-34`](src/setup/pci.rs#L31-L34 "MASTER")).
2. `MkPciConfigRead` walks the virtio capabilities; `MkMmioMap` maps the common, notify and device configuration regions through the shared transport `userland/nonos_virtio`, no ISR ([`userland/capsule_driver_virtio_input/src/setup/sequence.rs:38-43`](src/setup/sequence.rs#L38-L43 "map_window")).
3. `MkDmaMap` takes one coherent 4096-byte page; a shorter grant is given back ([`userland/capsule_driver_virtio_input/src/setup/dma.rs:25-35`](src/setup/dma.rs#L25-L35 "RING_BYTES")).
4. Reset, ACKNOWLEDGE, DRIVER, features VERSION_1 (and ACCESS_PLATFORM when offered, no device feature), FEATURES_OK, event queue 0 at up to 64 entries with no MSI-X vector; the status queue stays off, so no LED is lit ([`userland/capsule_driver_virtio_input/src/init/handshake.rs:17-19`](src/init/handshake.rs#L17-L19 "ACCESS_PLATFORM"), [`userland/capsule_driver_virtio_input/src/init/handshake.rs:30-46`](src/init/handshake.rs#L30-L46 "choose_size")).
5. Bus mastering only now, once the device was reset and holds this ring, since a device left live may still hold old ring addresses ([`userland/capsule_driver_virtio_input/src/setup/pci.rs:17-22`](src/setup/pci.rs#L17-L22 "Bus Master"), [`userland/capsule_driver_virtio_input/src/setup/sequence.rs:55`](src/setup/sequence.rs#L55 "pci::MASTER")).
6. The `ABS_X` and `ABS_Y` ranges from the configuration, each min and max read under the generation counter; a size below 8 bytes means no axis ([`userland/capsule_driver_virtio_input/src/init/axes.rs:46-56`](src/init/axes.rs#L46-L56 "stable_read")).
7. Every descriptor aimed at its own 8-byte buffer and offered, `VIRTQ_AVAIL_F_NO_INTERRUPT` set, DRIVER_OK, a kick ([`userland/capsule_driver_virtio_input/src/queue/ring.rs:49-68`](src/queue/ring.rs#L49-L68 "AVAIL_F_NO_INTERRUPT"), [`userland/capsule_driver_virtio_input/src/setup/ready.rs:29-38`](src/setup/ready.rs#L29-L38 "driver_ok")).

The boot line names the device (printable bytes, at most 32) and says "absolute pointer" when both axes exist ([`userland/capsule_driver_virtio_input/src/say.rs:34-41`](src/say.rs#L34-L41 "absolute pointer"), [`userland/capsule_driver_virtio_input/src/constants/cfg.rs:29`](src/constants/cfg.rs#L29 "NAME_MAX")).

## The event page

| Part | Offset | Size | Source |
|---|---|---|---|
| Descriptor table | 0 | 64 x 16 bytes | [`userland/capsule_driver_virtio_input/src/constants/queue.rs:21-22`](src/constants/queue.rs#L21-L22 "DESC_OFF") |
| Available ring | 1024 | 6 + 64 x 2 bytes | [`userland/capsule_driver_virtio_input/src/constants/queue.rs:23`](src/constants/queue.rs#L23 "AVAIL_OFF") |
| Used ring | 2048 | 6 + 64 x 8 bytes | [`userland/capsule_driver_virtio_input/src/constants/queue.rs:24`](src/constants/queue.rs#L24 "USED_OFF") |
| Event buffers | 3072 | 64 x 8 bytes | [`userland/capsule_driver_virtio_input/src/constants/queue.rs:25-27`](src/constants/queue.rs#L25-L27 "EVENT_BYTES") |

Compile-time asserts hold each part inside the page ([`userland/capsule_driver_virtio_input/src/constants/queue.rs:37-40`](src/constants/queue.rs#L37-L40 "RING_BYTES")).

## Poll loop

One loop drains the used ring of every function, at most one ring size per pass, offers each buffer again, kicks the device, and sleeps 4 ms when nothing came ([`userland/capsule_driver_virtio_input/src/serve.rs:28-67`](src/serve.rs#L28-L67 "POLL_MS"), [`userland/capsule_driver_virtio_input/src/constants/queue.rs:32-34`](src/constants/queue.rs#L32-L34 "POLL_MS")).
A used element whose id is past the ring is skipped; one shorter than 8 bytes is offered again unread ([`userland/capsule_driver_virtio_input/src/serve.rs:47-53`](src/serve.rs#L47-L53 "EVENT_BYTES")).

## What it posts

| Linux event | NONOS event |
|---|---|
| `EV_ABS` `ABS_X`/`ABS_Y`, then `SYN_REPORT` | `INPUT_KIND_POINTER_ABS`, x and y scaled from the axis range into 0..`INPUT_ABS_MAX` |
| `EV_REL` `REL_X`/`REL_Y` | `INPUT_KIND_POINTER_REL`, summed per report |
| `EV_REL` `REL_WHEEL`, `BTN_GEAR_UP`/`DOWN` | `INPUT_KIND_WHEEL`, delta_y +1 up |
| `BTN_LEFT`/`RIGHT`/`MIDDLE`/`SIDE`/`EXTRA` | `INPUT_KIND_BUTTON_DOWN`/`UP`, buttons 1 to 5 |
| `EV_KEY` below `BTN_MISC` | `INPUT_KIND_KEY_DOWN`/`UP`, the code the PS/2 driver posts for the same key |

Device side: `struct virtio_input_event`, le16 type, le16 code, le32 value ([`userland/capsule_driver_virtio_input/src/events/raw.rs:27-33`](src/events/raw.rs#L27-L33 "decode")). Host side: the 32-byte `InputEvent` of `abi/wire.toml` `[input.event_v1]` ([`abi/wire.toml:54`](../../abi/wire.toml#L54 "input.event_v1"), [`userland/capsule_driver_virtio_input/src/post.rs:21-33`](src/post.rs#L21-L33 "input_event_post")).
Sources: the report ([`userland/capsule_driver_virtio_input/src/events/report.rs:39-60`](src/events/report.rs#L39-L60 "SYN_DROPPED")), scaling, with an axis that gave no range taken as already 0..`INPUT_ABS_MAX` ([`userland/capsule_driver_virtio_input/src/events/gather.rs:28-38`](src/events/gather.rs#L28-L38 "input_abs_scale")), buttons and gears ([`userland/capsule_driver_virtio_input/src/events/buttons.rs:25-45`](src/events/buttons.rs#L25-L45 "gear_step")).
A report posts its position, then motion, wheel and buttons in order, so a click lands where the pointer went ([`userland/capsule_driver_virtio_input/src/events/post_pointer.rs:30-44`](src/events/post_pointer.rs#L30-L44 "post_pointer")). At most 8 button changes are kept per report ([`userland/capsule_driver_virtio_input/src/events/pointer.rs:21`](src/events/pointer.rs#L21 "MAX_BUTTONS")). `SYN_DROPPED` throws the gathered report away. A post the ring refuses is dropped.

Keys resolve through the active layout as the PS/2 driver resolves them: Linux codes 1 to 88 in three tables, the rest extended ([`userland/capsule_driver_virtio_input/src/keyboard/codes/mod.rs:27-34`](src/keyboard/codes/mod.rs#L27-L34 "keycode_for")); keypad keys (71 to 83, 98) keep their code under every layout ([`userland/capsule_driver_virtio_input/src/keyboard/codes/mod.rs:38-40`](src/keyboard/codes/mod.rs#L38-L40 "is_keypad")).
Ctrl+Alt+Space cycles the layout and is consumed; mute and power act once per press; a release carries the code its press went down with ([`userland/capsule_driver_virtio_input/src/keyboard/state.rs:39-68`](src/keyboard/state.rs#L39-L68 "KEYCODE_POWER"), [`userland/capsule_driver_virtio_input/src/keyboard/publish.rs:35-43`](src/keyboard/publish.rs#L35-L43 "release_first")).

## Failure and exit codes

A function that fails after its regions are mapped is reset, then its regions, page and claim given back, and the others run on ([`userland/capsule_driver_virtio_input/src/setup/input.rs:47-58`](src/setup/input.rs#L47-L58 "abandon")). Each function gets its own bounded schedule, retried for at most 10000 ms ([`userland/capsule_driver_virtio_input/src/main.rs:59-64`](src/main.rs#L59-L64 "bring_up"), [`userland/libc/src/bringup/deadline.rs:26`](../libc/src/bringup/deadline.rs#L26 "BRINGUP_BUDGET_MS")).
Exit 1 on a failed heap init, 2 (`EXIT_ABSENT`) with none present, 6 (`EXIT_GAVE_UP`) with none up ([`userland/capsule_driver_virtio_input/src/main.rs:40`](src/main.rs#L40 "EXIT_HEAP_INIT"), [`userland/capsule_driver_virtio_input/src/main.rs:54-67`](src/main.rs#L54-L67 "EXIT_GAVE_UP")).

## Privacy and state

Events are posted and forgotten: nothing is logged or kept beyond the keys held down at the moment and the report being gathered. The capsule owns its rings, the gathered report and the keyboard state; the input router owns the cursor and where every event goes.

## Images and testing

Built in by `nonos-capsule-driver-virtio-input`, carried by `microkernel-driver-virtio-input` and `microkernel-full-gui` ([`Cargo.toml:778-782`](../../Cargo.toml#L778-L782 "microkernel-driver-virtio-input"), [`Cargo.toml:1274-1304`](../../Cargo.toml#L1274-L1304 "microkernel-full-gui")). Release target: under QEMU with `-device virtio-tablet-pci`, the pointer follows the host mouse without a grab, and a virtio keyboard types as a PS/2 one does.
`userland/virtio_input_proofs` includes the shipping constants, DMA map, events, post and queue by path, and replaces only the layout source with a per-thread setting ([`userland/virtio_input_proofs/src/lib.rs:17-33`](../virtio_input_proofs/src/lib.rs#L17-L33 "shipping source")). It holds the ring over host memory, the event-to-report translation, the post order and the keyboard against the PS/2 tables.

## Explicit non-goals today

No LEDs (status queue), no multitouch, no force feedback.

## Verification

- Build: `make -B nonos-mk-driver-virtio-input`
- Proofs: `cd userland/virtio_input_proofs && cargo test --release`
- Static gate: `bash nonos-ci/run-static-checks.sh`
