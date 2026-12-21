# capsule_driver_bt_usb: failures, wire, state and release

This page covers how the capsule fails, what it implements today, its wire
format and state, the rules it runs by, and its release target, evidence and
verification.

## Failure model

Every wait is bounded: a command by the HCI poll budget ([`state.rs:29`](../../nonos_bt_hci/src/host/state.rs#L29 "POLL_BUDGET")), a scan by 10 s
([`find.rs:32`](../src/link/find.rs#L32 "SCAN_MS")), pairing and ATT by their 30 s timers ([`timers.rs:17-18`](../src/link/timers.rs#L17-L18 "timers")).
Data from the peer that does not parse costs that PDU only ([`acl.rs:17-20`](../src/link/acl.rs#L17-L20 "ACL")). A link this host gives up on
ends with Disconnect and a 30 s pause ([`ended.rs:17-19`](../src/run/ended.rs#L17-L19 "link"), [`ended.rs:31`](../src/run/ended.rs#L31 "BACK_OFF_MS")).
A failed USB transfer gives the controller back ([`serve.rs:20-22`](../src/link/serve.rs#L20-L22 "loop")). A failed random draw stops the
capsule rather than pair with guessable keys ([`draw.rs:17-19`](../src/run/draw.rs#L17-L19 "random")).

A controller that lies is bounded too:
- **It resets itself.** A Hardware Error, or a Reset it completes
  unasked, ends the link and gives the controller back, to be bound and
  brought up again: `controller given back: controller reset itself`
  ([`error.rs:41-46`](../../nonos_bt_hci/src/error.rs#L41-L46 "NotBluetooth"), [`say.rs:48`](../src/run/say.rs#L48 "Reset")). A
  reset without a word leaves the link quiet. After 10 s with nothing
  from the peer, the controller is asked with Read RSSI whether it still
  has the link, and one that does not has reset ([`alive.rs:17-21`](../src/link/alive.rs#L17-L21 "link"), [`alive.rs:29`](../src/link/alive.rs#L29 "QUIET_MS")).
- **It stops answering.** The next command waits the poll budget, then
  the controller is given back ([`error.rs:28`](../../nonos_bt_hci/src/error.rs#L28 "budget")).
- **It keeps ACL buffers.** A PDU that finds no buffer for 32 s, the
  greatest supervision timeout, ends the link ([`alive.rs:21-24`](../src/link/alive.rs#L21-L24 "PDU"), [`alive.rs:30`](../src/link/alive.rs#L30 "CREDIT_MS")).
- **It gives the handle of an open link to another link.** This link ends.
  A link this host never asked for is ended with Disconnect ([`stray.rs:17-23`](../src/link/stray.rs#L17-L23 "Connection")).
- **It floods events.** One is taken a turn, beside the data of the peer ([`serve.rs:17-19`](../src/link/serve.rs#L17-L19 "turn")).
- **It says the link is no longer encrypted** (Encryption Change off or
  failed, or a failed key refresh). The link ends, and nothing more is
  sent on it, not even what was already waiting ([`sealed.rs:17-21`](../src/link/sealed.rs#L17-L21 "Encryption")).

However a link ends, every key and button still down goes up ([`serve.rs:22-23`](../src/link/serve.rs#L22-L23 "key")). A
controller given back is first told to Reset, so it keeps no link, key
or scan of those of this capsule ([`forget.rs:17-19`](../src/link/forget.rs#L17-L19 "Reset")).

## Current implemented surface

[The layers](controllers.md#the-layers) and [the link](controllers.md#a-link): one controller, one HID device at a time
([`stray.rs:18-19`](../src/link/stray.rs#L18-L19 "central")), Boot Protocol keyboard and mouse.

## Wire format

HCI over USB: commands as class request 0x20/0 on the default endpoint
([`pipes.rs:34`](../../nonos_bt_hci/src/usb/pipes.rs#L34 "COMMAND")), events from the interrupt endpoint, ACL data on
the bulk pair ([`mod.rs:17-18`](../src/usb/mod.rs#L17-L18 "USB")). Toward driver.xhci0, each request
carries its 20-byte header and each reply adds a 4-byte signed status
([`wire.rs:17-24`](../../nonos_usbnet/src/xhci/wire.rs#L17-L24 "header")):

```text
magic_le32, version_le16, op_le16, flags_le16, 0_le16, request_id_le32, len_le32
```

## State ownership

`driver.bt_usb0` owns the three endpoints of the bound controller ([`bind.rs:17-20`](../src/usb/bind.rs#L17-L20 "configuration")), the HCI
host command and buffer state, and the session of one link: its pairing state,
its keys, its HID host and the keys held down ([`keys.rs:32-41`](../src/hid/keys.rs#L32-L41 "Keys")), and the bonds and the IRK of this
host ([`bonds.rs:17-20`](../src/run/bonds.rs#L17-L20 "bonds")). driver.xhci0 owns slots,
endpoint contexts, rings and DMA ([Capsule.mk](../Capsule.mk#L27-L28 "Driver")).

## Operating rules

- Keep USB transfer mechanics in driver.xhci0 ([Capsule.mk](../Capsule.mk#L27-L28 "Driver")).
- Send no vendor command but the setup of Intel, the pinned setup of MediaTek or
  the patch load of the RTL8821C (`vendor/`, [`mod.rs:7-9`](../src/vendor/mod.rs#L7-L9 "intel")).
- Pair with LE Secure Connections only; never fall back to legacy pairing ([`start.rs:32-33`](../../nonos_bt_smp/src/pairing/start.rs#L32-L33 "Secure")).
- Read the HID service only on an encrypted link ([`open.rs:17-19`](../src/link/open.rs#L17-L19 "session")).
- Bound every length the controller or the peer sends before using it ([`limit.rs:17-24`](../src/usb/limit.rs#L17-L24 "endpoint")).

## Release target

```text
Bluetooth keyboard -> USB controller -> driver.xhci0 -> driver.bt_usb0 -> input ring
```

Typing in an application with a Bluetooth keyboard, after pairing once ([`keyboard_tests.rs:4-5`](../../bt_usb_proofs/src/realtek/keyboard_tests.rs#L4-L5 "keyboard")).

## Release evidence

Build and host-proof evidence, in a host run on 2026-12-21: `bt_usb_proofs`, 203 tests passed, among them the RTL8821C bring-up and a keyboard and a mouse end to end
with the Bluetooth panel of Settings ([`mod.rs:4-7`](../../bt_usb_proofs/src/realtek/mod.rs#L4-L7 "RTL8821C")); `nonos_bt_rtl_proofs`
([Cargo.toml](../../nonos_bt_rtl_proofs/Cargo.toml#L8 "nonos_bt_rtl_proofs")), 37 passed; the HCI, SMP and HOGP proofs underneath.
Runtime evidence still needs a QEMU boot of an image that carries it and
a real controller and keyboard ([checklist](../../../docs/hardware/real-hardware-checklist.md)).

## Release checklist

- B-43 applied to capsule_driver_xhci ([Capsule.mk](../Capsule.mk#L6-L7 "B-43")).
- Capsule builds with zero warnings; clippy clean.
- `bt_usb_proofs`, `nonos_bt_hci_proofs`, `nonos_bt_smp_proofs` and `nonos_bt_hogp_proofs` pass
  ([Cargo.toml](../../nonos_bt_hci_proofs/Cargo.toml#L8 "nonos_bt_hci_proofs"), [Cargo.toml](../../nonos_bt_smp_proofs/Cargo.toml#L8 "nonos_bt_smp_proofs"),
  [Cargo.toml](../../nonos_bt_hogp_proofs/Cargo.toml#L8 "nonos_bt_hogp_proofs")).
- The kernel spawns the capsule ([`drivers_bt.rs:26-35`](../../../src/userspace/init/spawn_plan/drivers_bt.rs#L26-L35 "feature")).
- On hardware: `bt-usb: controller up`, `paired`, `HID ready: keyboard`,
  then keys in an application.

## Explicit non-goals today

BR/EDR (Classic) devices, more than one device at a time ([`stray.rs:18-19`](../src/link/stray.rs#L18-L19 "central")), Report Protocol
(media keys, absolute pointers; HID is set to Boot Protocol, [`sources.rs:51`](../../nonos_bt_hogp/src/host/sources.rs#L51 "BOOT_PROTOCOL")), firmware loading for vendors
other than Intel, MediaTek and the RTL8821C of Realtek ([`mod.rs:7-9`](../src/vendor/mod.rs#L7-L9 "intel")), and bonds kept past this boot
([`bonds.rs:19-20`](../src/run/bonds.rs#L19-L20 "boot")). The pairing dialog is that of Settings, over NBTC ([`user.rs:17-18`](../src/nbtc/user.rs#L17-L18 "Settings")).

## Verification

`cd userland/bt_usb_proofs && RUST_TEST_THREADS=1 cargo test --release`
([README](../../bt_usb_proofs/README.md#L78 "RUST_TEST_THREADS")), and `cd userland/nonos_bt_rtl_proofs && cargo test`; the
capsule `cargo build --release` and `cargo clippy` for x86_64-nonos-user. Not verified under QEMU or on hardware.
