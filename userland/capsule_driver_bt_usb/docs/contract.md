# capsule_driver_bt_usb: microkernel contract, authority and lifecycle

This page covers what the capsule asks of the microkernel, the interface it
serves, the authority it holds, what it keeps, and how it runs.

## Microkernel contract

The manifest grants `IPC`, `Memory`, `Crypto`, `DeviceEnum`, `InputSource` and `Keyring`, with `Debug` optional. DeviceEnum is enumerate-only and claims nothing: it is what `MkInstallSource` serves firmware packages on the boot medium to (the MediaTek patch):

```text
CAPSULE_REQUIRED_CAPS = 0x10208038
```

The capsule finds driver.xhci0 and the keyring with `MkServiceLookup`, and
its own pid for the owner check of the keyring by looking up driver.bt_usb0; it
calls both with `MkIpcCall` (bounded by a timeout). It waits with `MkIpcRecvFrom` and a
timeout on its own inbox, answers each NBTC request there with
`MkIpcReply`, and looks up who holds `app.settings` and `desktop_shell`
with `MkServiceLookup` for each. It posts input with
`MkInputEventPost`, draws pairing keys and nonces, its IRK and its
addresses with `CryptoRandom`, reads the clock with `MkUptimeMs`, and
writes its `bt-usb:` lines with `MkDebug`. It makes no enumeration, MMIO, IRQ, DMA or PIO broker syscall:
driver.xhci0 owns the controller.

## Interface contract

Requests are NBTC v1 ([the protocol](nbtc.md#nbtc-v1)). Its other outputs are input events, the
same kinds and codes driver.usb_hid0 posts:

| Event | From |
|---|---|
| `INPUT_KIND_KEY_DOWN`, `INPUT_KIND_KEY_UP` | boot keyboard reports, through the USB HID driver keymap, layout and repeat |
| `INPUT_KIND_BUTTON_DOWN`, `INPUT_KIND_BUTTON_UP` | boot mouse buttons 1 to 3 |
| `INPUT_KIND_POINTER_REL` | boot mouse motion |

Toward driver.xhci0 it uses the operations of `nonos_usbnet` (slots,
descriptors, control, bulk) and two of its own: 0x0009 to add the event
endpoint and 0x000E to read it.

## Authority

```text
allowed:   HCI over USB, the firmware download of Intel (carried files only), the patch download of MediaTek (pinned package files only), Realtek RTL8821C patch load (the pinned embedded files only), L2CAP fixed channels, SMP pairing, ATT/GATT client, HOGP boot reports, input events, NBTC to Settings and the shell
forbidden: xHCI ownership, USB scheduling, DMA buffers, Intel firmware from outside the image, MediaTek firmware other than those of the pinned package, Realtek firmware other than the pinned RTL8821C patch, BR/EDR, keys anywhere but this process and its own keyring records
```

## Privacy and persistence

The scan is passive: nothing of this host goes on the air until it
connects to a HID device. The private key of Pairing is drawn from the kernel
and overwritten when dropped (`nonos_p256`). A bond (LTK, the peer IRK
and identity address) and the IRK of this host are kept as keyring records
of types 10 and 11, owned by driver.bt_usb0, or in the memory of this capsule;
either way only for this boot (Decision 27). Every copy read back is
overwritten once decoded. The log carries no address, no key and no
input and no passkey: the passkey goes to Settings by the PASSKEY of NBTC alone
(bt_usb_proofs' `log_tests` read every `say` in this source). This host scans and
connects from a resolvable private address renewed every 15 minutes;
only bonded peers, given its IRK, can tell two of them apart.

## Runtime lifecycle

Started at boot wherever an xHCI controller is (the spawn plan
`drivers_bt.rs`): the kernel enumerates no USB device, so whether a
Bluetooth controller is there is known only once this capsule looks. Every second the free root ports
are looked at; a controller is bound, brought up, and runs links one after
another (scan, connect, pair, serve) until a USB transfer fails or the
controller stops answering. Its slot is then given back and the ports are
looked at again; a port that fails three binds is left until it reconnects.
