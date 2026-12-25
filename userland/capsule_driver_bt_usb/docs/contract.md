# capsule_driver_bt_usb: microkernel contract, authority and lifecycle

This page covers what the capsule asks of the microkernel, the interface it
serves, the authority it holds, what it keeps, and how it runs.

## Microkernel contract

The manifest grants `IPC`, `Memory`, `Crypto`, `DeviceEnum`, `InputSource` and `Keyring`, with `Debug` optional
([Capsule.mk](../Capsule.mk#L29 "CAPSULE_REQUIRED_CAPS"), [Capsule.mk](../Capsule.mk#L31 "CAPSULE_OPTIONAL_CAPS")).
DeviceEnum is enumerate-only and claims nothing: it is what `MkInstallSource` serves firmware packages on the boot medium to (the MediaTek patch)
([Capsule.mk](../Capsule.mk#L25-L29 "DeviceEnum"), [`glue.rs:13`](../src/vendor/mediatek/glue.rs#L13 "mk_install_source")):

```text
CAPSULE_REQUIRED_CAPS = 0x10208038
```

The capsule finds the keyring with a service lookup, and its own pid for the owner check of the keyring by looking up driver.bt_usb0
([`connect.rs:27-35`](../src/ring/connect.rs#L27-L35 "KEYRING")); it calls the keyring with `ipc_call`, bounded by a 1 s timeout
([`ipc.rs:29`](../src/ring/ipc.rs#L29 "TIMEOUT_MS"), [`ipc.rs:46`](../src/ring/ipc.rs#L46 "ipc_call")). driver.xhci0 is found by name
([`finder.rs:32`](../src/run/finder.rs#L32 "XHCI")). It waits with `ipc_recv_from` (MkIpcRecvFrom) and a timeout on its own inbox
([`desk.rs:76`](../src/run/desk.rs#L76 "ipc_recv_from")), answers each NBTC request there with `ipc_reply`, and looks up who holds
`app.settings` and `desktop_shell` for each ([`serve.rs:26-35`](../src/run/serve.rs#L26-L35 "serve"),
[`serve.rs:43-47`](../src/run/serve.rs#L43-L47 "owner_of")). It posts input with `input_event_post`
([`post_wire.rs:17-22`](../../capsule_driver_usb_hid/src/hid/post_wire.rs#L17-L22 "input_event_post")), draws pairing keys and nonces,
its IRK and its addresses with `random_fill` ([`draw.rs:17-31`](../src/run/draw.rs#L17-L31 "random")), hashes the MediaTek patch with
`hash_into` ([`glue.rs:43`](../src/vendor/mediatek/glue.rs#L43 "hash_into")), reads the clock with `mk_uptime_ms`, and writes its
`bt-usb:` lines with `debug_line` ([`say.rs:23-29`](../src/run/say.rs#L23-L29 "say")). It makes no MMIO, IRQ, DMA or PIO broker syscall:
driver.xhci0 owns the controller ([Capsule.mk](../Capsule.mk#L28-L29 "Irq")).

## Interface contract

Requests are NBTC v2 ([the protocol](nbtc.md#nbtc-v2)). Its other outputs are input events, the
same kinds and codes driver.usb_hid0 posts, through the files of that driver
([`mod.rs:24-39`](../src/hid/mod.rs#L24-L39 "keys")):

| Event | From |
|---|---|
| `INPUT_KIND_KEY_DOWN`, `INPUT_KIND_KEY_UP` | boot keyboard reports, through the USB HID driver keymap, layout and repeat ([`mod.rs:24-35`](../src/hid/mod.rs#L24-L35 "keys")) |
| `INPUT_KIND_BUTTON_DOWN`, `INPUT_KIND_BUTTON_UP` | boot mouse buttons 1 to 3 ([`keys.rs:63-64`](../src/hid/keys.rs#L63-L64 "ButtonDown"), [`mouse.rs:54-61`](../../nonos_bt_hogp/src/report/mouse.rs#L54-L61 "0")) |
| `INPUT_KIND_POINTER_REL` | boot mouse motion ([`keys.rs:65-67`](../src/hid/keys.rs#L65-L67 "Motion")) |
| `INPUT_KIND_WHEEL` | boot mouse wheel ([`keys.rs:70`](../src/hid/keys.rs#L70 "Wheel")) |

Toward driver.xhci0 it uses the operations of `nonos_usbnet` (slots,
descriptors, control, bulk) and two of its own: 0x0009 to add the event
endpoint and 0x000E to read it ([`ops.rs:28-29`](../src/usb/ops.rs#L28-L29 "OP_ALLOC_TRANSFER_RING")).

## Authority

```text
allowed:   HCI over USB, the firmware download of Intel (carried files only), the patch download of MediaTek (pinned package files only), Realtek RTL8821C patch load (the pinned embedded files only), L2CAP fixed channels, SMP pairing, ATT/GATT client, HOGP boot reports, input events, NBTC to Settings and the shell
forbidden: xHCI ownership, USB scheduling, DMA buffers, Intel firmware from outside the image, MediaTek firmware other than those of the pinned package, Realtek firmware other than the pinned RTL8821C patch, BR/EDR, keys anywhere but this process and its own keyring records
```

The vendor rows are the Intel carried table ([`carried.rs:17-22`](../src/vendor/intel/carried.rs#L17-L22 "firmware")), the MediaTek pins
([`pins.rs:14`](../src/vendor/mediatek/pins.rs#L14 "PINS")) and the embedded Realtek files
([`mod.rs:14`](../src/vendor/realtek/mod.rs#L14 "firmware")).

## Privacy and persistence

The scan is passive: nothing of this host goes on the air until it
connects to a bonded device, or to a new one while the pairing window is open
([`drivers_bt.rs:21-24`](../../../src/userspace/init/spawn_plan/drivers_bt.rs#L21-L24 "no")). The private key of pairing is
overwritten when dropped ([`ecdh.rs:53-56`](../../nonos_p256/src/ecdh.rs#L53-L56 "Drop")). A bond (LTK, the peer IRK
and identity address) and the IRK of this host are kept as keyring records
of types 10 and 11 ([`types.rs:25-27`](../../nonos_bt_bond/src/keys/types.rs#L25-L27 "KIND_BOND")), owned by driver.bt_usb0, or in the
memory of this capsule; either way only for this boot ([`bonds.rs:17-20`](../src/run/bonds.rs#L17-L20 "bonds")). The name a device advertised is held beside its bond in the memory of this capsule alone, never as a keyring record, and goes to Settings in BONDS as sent ([`tell.rs:111`](../src/nbtc/tell.rs#L111 "name_of")). The log carries no
address, name, key or passkey: the passkey goes to Settings by the PASSKEY of NBTC alone, and a proof reads every `say` call in this
source ([`log_tests.rs:4-7`](../../bt_usb_proofs/src/realtek/log_tests.rs#L4-L7 "log")). This host scans and
connects from a resolvable private address renewed every 15 minutes
([`rotation.rs:27`](../../nonos_bt_bond/src/rotation.rs#L27 "ROTATE_MS")); only bonded peers, given its IRK, can tell two of them
apart ([`private.rs:17-21`](../src/link/private.rs#L17-L21 "privacy")).

## Runtime lifecycle

Started at boot wherever an xHCI controller is
([`drivers_bt.rs:26-35`](../../../src/userspace/init/spawn_plan/drivers_bt.rs#L26-L35 "feature")): the kernel enumerates no USB device,
so whether a Bluetooth controller is there is known only once this capsule looks
([`drivers_bt.rs:18-21`](../../../src/userspace/init/spawn_plan/drivers_bt.rs#L18-L21 "Bluetooth")). While none is bound the free root ports
are looked at after 1 s, then after twice as long each time, at most once a minute, since the USB host sends no word when a
device is plugged in ([`search.rs:24-26`](../src/run/search.rs#L24-L26 "MOST_MS"), [`search.rs:52-53`](../src/run/search.rs#L52-L53 "wait_ms"),
[`drive.rs:52`](../src/run/drive.rs#L52 "missed")); a controller is bound, brought up, and runs links one after
another until a USB transfer fails or the controller stops answering. Its slot is then given back and the ports are
looked at again ([`drive.rs:28-52`](../src/run/drive.rs#L28-L52 "run")); a port that fails three binds is skipped
([`book.rs:28`](../../nonos_usbnet/src/scan/book.rs#L28 "TRIES")) until it reconnects or every port is retried, once a minute
([`finder.rs:30`](../src/run/finder.rs#L30 "RETRY_ALL_MS")).
