# USB keyboards and mice

What `driver.usb_hid0` binds, how it reads USB keyboards and mice, and where their events go.

## What it binds

`driver.usb_hid0` reads the configuration of each device and binds its HID interfaces, class 03h, through an interrupt IN endpoint other than endpoint 0 ([`userland/capsule_driver_usb_hid/src/descriptors/binding.rs:36-70`](../../../userland/capsule_driver_usb_hid/src/descriptors/binding.rs#L36-L70 "from_pair"), `from_pair`):

| Interface | Bound as |
|---|---|
| boot subclass 01h, protocol 01h | keyboard |
| boot subclass 01h, protocol 02h | mouse |
| any other HID interface | read through its report descriptor: a layout the driver can read, else a gamepad layout ([`userland/capsule_driver_usb_hid/src/orchestrator/device_for.rs:57-66`](../../../userland/capsule_driver_usb_hid/src/orchestrator/device_for.rs#L57-L66 "read_report")) |

On 2026-12-20 a device with a boot keyboard or boot mouse interface no longer keeps only those: the configuration walk binds every HID interface it finds, media and system controls included ([`userland/capsule_driver_usb_hid/src/descriptors/parse.rs:29-55`](../../../userland/capsule_driver_usb_hid/src/descriptors/parse.rs#L29-L55 "hid_bindings")). A boot interface that refuses the boot protocol is read through its report descriptor instead ([`userland/capsule_driver_usb_hid/src/orchestrator/device_for.rs:46-56`](../../../userland/capsule_driver_usb_hid/src/orchestrator/device_for.rs#L46-L56 "set_boot_protocol")). Up to 8 interfaces are bound per device ([`userland/capsule_driver_usb_hid/src/protocol/limits.rs:25`](../../../userland/capsule_driver_usb_hid/src/protocol/limits.rs#L25 "MAX_HID_BINDINGS"), `MAX_HID_BINDINGS`), and the packet of the endpoint must hold a whole report ([`userland/capsule_driver_usb_hid/src/descriptors/packet_size.rs:30-41`](../../../userland/capsule_driver_usb_hid/src/descriptors/packet_size.rs#L30-L41 "holds_a_report"), `holds_a_report`).

## Boot protocol only

The driver puts keyboards and mice in the boot protocol with SET_PROTOCOL, and asks keyboards with SET_IDLE(0) to report only on change ([`userland/capsule_driver_usb_hid/src/orchestrator/device_for.rs:41-64`](../../../userland/capsule_driver_usb_hid/src/orchestrator/device_for.rs#L41-L64 "SET_PROTOCOL"), `SET_PROTOCOL`). A keyboard or mouse that takes the boot protocol is read in the boot layout; any other interface, and one that refuses SET_PROTOCOL, is read through its report descriptor, else as a gamepad, else not at all ([`userland/capsule_driver_usb_hid/src/orchestrator/device_for.rs:46-66`](../../../userland/capsule_driver_usb_hid/src/orchestrator/device_for.rs#L46-L66 "device_for"), `device_for`). The reports it decodes:

- Keyboard: exactly 8 bytes, the modifiers, a reserved byte and six key slots. A report of any other length changes nothing ([`userland/hid_decode/src/boot_report.rs:34-41`](../../../userland/hid_decode/src/boot_report.rs#L34-L41 "parse"), `BootReport::parse`).
- Mouse: at least 3 bytes, five buttons, X and Y motion, and the wheel in a fourth byte when there is one; bytes past it are not read ([`userland/hid_decode/src/mouse_report.rs:31-43`](../../../userland/hid_decode/src/mouse_report.rs#L31-L43 "mouse_event"), `mouse_event`).
- Absolute pointer: read through the layout of its report descriptor, with X and Y scaled from their logical range onto 0 to 0x7FFF; a report with no position, a pen out of range or a finger lifted, moves nothing ([`userland/capsule_driver_usb_hid/src/hid/report/pointer.rs:35-60`](../../../userland/capsule_driver_usb_hid/src/hid/report/pointer.rs#L35-L60 "pointer_report"), `pointer_report`).

On a device that keeps its boot interfaces, media keys sent on a separate consumer-control interface are not read ([`userland/hid_decode/src/usage_keycode/map.rs:61-64`](../../../userland/hid_decode/src/usage_keycode/map.rs#L61-L64 "KEYCODE_MUTE"), `KEYCODE_MUTE`).

## Keys

- Letters, digits and symbols resolve through the shared layout tables in `nonos_keymap`, so a USB and a PS/2 keyboard agree on every layout ([`userland/capsule_driver_usb_hid/src/hid/keymap/mod.rs:19-22`](../../../userland/capsule_driver_usb_hid/src/hid/keymap/mod.rs#L19-L22 "nonos_keymap"), `nonos_keymap`).
- The layout follows the keyboard layout the [policy store](../../overview/glossary-peer-list.md#policy-store) holds, read at each key press, so a layout chosen in setup applies to the very next key; a store that does not answer within 20 ms is not asked again for a second ([`userland/capsule_driver_usb_hid/src/hid/active.rs:31-32`](../../../userland/capsule_driver_usb_hid/src/hid/active.rs#L31-L32 "POLICY"), `POLICY`). Ctrl with the left Alt and Space cycles it inside the driver, and that chord never reaches an app ([`userland/capsule_driver_usb_hid/src/hid/keyboard/push_key.rs:25-33`](../../../userland/capsule_driver_usb_hid/src/hid/keyboard/push_key.rs#L25-L33 "cycle"), `cycle`).
- Mute, Volume Down, Volume Up and Power from the keyboard usage page post the system key codes 0x1301 to 0x1304 ([`userland/hid_decode/src/usage_keycode/map.rs:61-67`](../../../userland/hid_decode/src/usage_keycode/map.rs#L61-L67 "KEYCODE_MUTE"), `KEYCODE_MUTE`). The input router hands them to the desktop shell whatever window has focus ([`userland/capsule_input_router/src/route/shell_keys.rs:42-54`](../../../userland/capsule_input_router/src/route/shell_keys.rs#L42-L54 "is_shell_key"), `is_shell_key`).
- The Sleep key of a consumer or system control interface posts 0x1309, from the usage 0xF8 it comes out as ([`userland/hid_decode/src/report/media.rs:30`](../../../userland/hid_decode/src/report/media.rs#L30 "MEDIA_KEYS"), [`userland/hid_decode/src/usage_keycode/map.rs:66`](../../../userland/hid_decode/src/usage_keycode/map.rs#L66 "KEYCODE_SLEEP")). It acts once per press. The router does not yet count it among the keys it hands the shell, so it reaches the window with focus.
- A held key repeats after 500 ms, about 30 times a second, and stops by itself after 30 s, because a boot keyboard pulled out with a key down sends no release ([`userland/hid_decode/src/repeat/timing.rs:26`](../../../userland/hid_decode/src/repeat/timing.rs#L26 "LIMIT_MS"), `LIMIT_MS`).

## Where events go

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
sequenceDiagram
    participant K as USB keyboard
    participant X as driver.xhci0
    participant H as driver.usb_hid0
    participant R as input_router
    participant W as focused window
    H->>X: OP_INTERRUPT_IN
    X->>K: interrupt IN
    X-->>H: 8-byte report
    H->>R: key event through the kernel input ring
    R->>W: key press
```

`driver.usb_hid0` polls each bound endpoint through `driver.xhci0` and posts every key and pointer event to the kernel input ring with `input_event_post` ([`userland/capsule_driver_usb_hid/src/hid/post_wire.rs:17-23`](../../../userland/capsule_driver_usb_hid/src/hid/post_wire.rs#L17-L23 "input_event_post"), `input_event_post`). The `input_router` [capsule](../../overview/glossary-boot-root-record.md#capsule) drains the ring in batches of up to 32 ([`userland/capsule_input_router/src/sources/kernel_ring.rs:21-39`](../../../userland/capsule_input_router/src/sources/kernel_ring.rs#L21-L39 "mk_input_event_post"), `MAX_BATCH`). It sends a key press to the focused window, asking the window manager which one that is, and sends the release wherever its press went ([`userland/capsule_input_router/src/route/keyboard.rs:24-55`](../../../userland/capsule_input_router/src/route/keyboard.rs#L24-L55 "route_keyboard"), `route_keyboard`).

The router holds the [capabilities](../../overview/glossary-boot-root-record.md#capability) IPC, Memory and InputSource, the word 0x200018 (`userland/capsule_input_router/Capsule.mk:14-16`, `CAPSULE_REQUIRED_CAPS`). `driver.usb_hid0` holds the same word ([`userland/capsule_driver_usb_hid/Capsule.mk:15`](../../../userland/capsule_driver_usb_hid/Capsule.mk#L15 "CAPSULE_REQUIRED_CAPS"), `CAPSULE_REQUIRED_CAPS`). No capsule may send to `driver.usb_hid0`: it is a [held endpoint](../../overview/glossary-hardware-broker.md#held-endpoint) the kernel keeps to itself (`src/services/registry/held_table.rs:27-29`, `driver.usb_hid0`).

## Finding devices

The driver looks up `driver.xhci0` for about 2 s, 100 tries 20 ms apart, and exits with code 2 when there is no controller ([`userland/capsule_driver_usb_hid/src/orchestrator/run.rs:28-46`](../../../userland/capsule_driver_usb_hid/src/orchestrator/run.rs#L28-L46 "LOOKUP_ATTEMPTS"), `LOOKUP_ATTEMPTS`). It then addresses every free root port with a device on it, three tries per port ([`userland/capsule_driver_usb_hid/src/orchestrator/enumerate/run.rs:33-56`](../../../userland/capsule_driver_usb_hid/src/orchestrator/enumerate/run.rs#L33-L56 "enumerate"), `enumerate`). It looks at the ports again whenever the bound devices have been quiet for 64 polls, so a keyboard plugged in later is bound too ([`userland/capsule_driver_usb_hid/src/orchestrator/run.rs:28-37`](../../../userland/capsule_driver_usb_hid/src/orchestrator/run.rs#L28-L37 "LOOKUP_ATTEMPTS"), `RESCAN_INTERVAL`). A device that is neither HID nor a hub is left alone. A keyboard or mouse behind a hub is not reached in this release; see [USB hubs](hubs.md).

The lines of the driver, such as `[USB-HID-ENUM] HID device bound`, are written with `mk_debug` (`userland/capsule_driver_usb_hid/src/orchestrator/poll/run.rs:37-40`, `mk_debug`). The kernel grants `driver.usb_hid0` no Debug capability ([`src/userspace/capsule_driver_usb_hid/spawn.rs:54-56`](../../../src/userspace/capsule_driver_usb_hid/spawn.rs#L54-L56 "requested_caps"), `requested_caps`), so they do not reach the [serial console](../../overview/glossary-rollback-index.md#serial-console) in this release.

## How it was verified

- `userland/usb_proofs` is the [proof crate](../../overview/glossary-peer-list.md#proof-crate). It runs the descriptor walk, every report decoder, hub descriptors and routing, unplugging, and a fuzz over device data on the host: 155 tests passed on 2026-12-21.
- `userland/input_proofs` covers, among the other input drivers, this driver usage to key code map and key repeat, and the input router routing: 216 tests, all passed on 2026-12-21.
- The `nonos-mk-plan-a-runtime` target hands its `QEMU_BLK_IMG` disk to `nonos-ci/plan-a-runtime.sh` ([`mk/40-boot-tests.mk:79-83`](../../../mk/40-boot-tests.mk#L79-L83 "QEMU_BLK_IMG")), which boots QEMU with that disk and a `usb-tablet` on the xHCI controller ([`nonos-ci/plan-a-runtime.sh:22-26`](../../../nonos-ci/plan-a-runtime.sh#L22-L26 "QEMU_BLK_IMG"), `QEMU_BLK_IMG`). No run of it is reported for this commit. The other make targets boot QEMU with a PS/2 keyboard and mouse. The comment on `QEMU_USB` says USB HID interrupt-IN transfers were not serviced under the macOS hvf accelerator ([`mk/10-qemu.mk:122-125`](../../../mk/10-qemu.mk#L122-L125 "QEMU_USB"), `QEMU_USB`); that host behaviour is not tested in this release.
- USB keyboards and mice have not been tested on hardware in this release.

## See also

- [USB and the xHCI host controller](README.md)
- [USB hubs](hubs.md)
- [Input drivers](../input/README.md)
- [PS/2 keyboard and mouse](../input/ps2.md)
- [I2C-HID touchpads](../input/i2c-hid.md)
- [Keyboard layouts](../../using/keyboard-layouts.md)
