# capsule_driver_bt_usb: the host, the layers, Realtek and a link

This page covers what the capsule needs from the USB host driver, the layers
it is built from, how it brings up a Realtek controller, and how a link to a
device is made.

## What it needs from driver.xhci0 (B-43, applied)

B-43 is what lets this capsule bind anything ([Capsule.mk](../Capsule.mk#L6-L7 "B-43")):
- one slot holds the event endpoint (interrupt IN) and the ACL bulk pair
  together ([`bind.rs:44-57`](../src/usb/bind.rs#L44-L57 "configure_interrupt"));
- an interrupt read is up to wMaxPacketSize bits 10:0, capped at 64
  octets, and a longer read is `E_INVAL` ([`limit.rs:17-24`](../src/usb/limit.rs#L17-L24 "B-43"));
- `OP_BULK_IN_POLL` (0x0014) is dispatched ([`wire.rs:42`](../../nonos_usbnet/src/xhci/wire.rs#L42 "OP_BULK_IN_POLL"),
  [`poll.rs:16`](../../capsule_driver_xhci/src/server/handlers/bulk/poll.rs#L16 "OP_BULK_IN_POLL")).

Without it, the ACL endpoints are refused, and the capsule
logs `controller not usable: ACL endpoints refused` ([`bind.rs:56`](../src/usb/bind.rs#L56 "ACL"),
[`probe.rs:54`](../src/run/probe.rs#L54 "not")).

## The layers

| Module | What it does |
|---|---|
| `usb` | Chooses the configuration with the Bluetooth interface (`choose`), arms each event read with the whole packet and never more than 64 octets (`limit`), and gives driver.xhci0 the three endpoints before SET_CONFIGURATION (`bind`) ([`mod.rs:17-24`](../src/usb/mod.rs#L17-L24 "USB"), [`bind.rs:17-20`](../src/usb/bind.rs#L17-L20 "Binding")). The interrupt operations are 0x0009 and 0x000E (`ops`, [`ops.rs:28-29`](../src/usb/ops.rs#L28-L29 "OP_ALLOC_TRANSFER_RING")). The client calls are those of `nonos_usbnet` ([Cargo.toml](../Cargo.toml#L25 "nonos_usbnet")). |
| `link` | One link, from scan to end, over `nonos_bt_hci`, `nonos_bt_smp` and `nonos_bt_hogp`. Its host side is the `Env` trait, so it holds no libc call ([`env.rs:18`](../src/link/env.rs#L18 "ring")). |
| `hid` | Input posting. The keymap, key event, repeat and posting files of `capsule_driver_usb_hid` are compiled here, so a Bluetooth key is posted with the same code, flags, layout and repeat as a USB one ([`mod.rs:24-40`](../src/hid/mod.rs#L24-L40 "keys")). |
| `ring` | The bond store `Keys` over the keyring: OP_STORE, OP_RETRIEVE, OP_DELETE and OP_LIST, with the layouts `capsule_keyring` reads ([`wire.rs:17-21`](../src/ring/wire.rs#L17-L21 "capsule_keyring"), [`keyring.rs:24`](../src/ring/keyring.rs#L24 "OP_DELETE")). |
| `nbtc` | NBTC v1, the protocol driver.bt_usb0 answers ([NBTC v1](nbtc.md#nbtc-v1)): the frame, who may ask what, and the board it reads and changes ([`mod.rs:17-18`](../src/nbtc/mod.rs#L17-L18 "Settings")). |
| `run` | The clock, log and random source; the desk, whose every wait answers NBTC; the bond store opened; finding the controller on the ports, and the loop of links ([`drive.rs:17-18`](../src/run/drive.rs#L17-L18 "controller")). |
| `vendor` | The setup of a controller before HCI bring-up, by its USB id: `intel` loads the firmware of an Intel controller, `mediatek` patches an MT7921 or MT7922, `realtek` patches an RTL8821C ([`mod.rs:7-9`](../src/vendor/mod.rs#L7-L9 "intel"); MediaTek and Intel in [their page](vendors.md)). |
| `firmware` | The RTL8821C patch and config, those of linux-firmware, embedded unmodified and pinned ([README](../firmware/README.md), [SHA256SUMS](../firmware/SHA256SUMS)). |

## A Realtek controller first

A controller on a Realtek USB id (vendor 0x0bda with the Bluetooth class,
or 0x13d3:0x3529, as the btusb.c of Linux v6.12 lists them,
[`ids.rs:4-6`](../../nonos_bt_rtl/src/ids.rs#L4-L6 "Realtek")) whose Read Local
Version names the ROM of the RTL8821C (LMP subversion 0x8821, HCI revision
0x000c, HCI version 8, [`chip.rs:5-17`](../../nonos_bt_rtl/src/chip.rs#L5-L17 "RTL8821C")) is given the patch of Realtek before bring-up:
`nonos_bt_rtl` reads its ROM version (vendor command 0xfc6d), takes the
patch for it from `rtl8821c_fw.bin`, appends `rtl8821c_config.bin`, and
sends the whole by vendor command 0xfc20 ([`load.rs:21-22`](../../nonos_bt_rtl/src/load.rs#L21-L22 "READ_ROM_VERSION")) in 252-octet
fragments, the last marked ([`fragments.rs:4-12`](../../nonos_bt_rtl/src/fragments.rs#L4-L12 "0xfc20")). A Realtek controller already running a
patch is left as it is ([`mod.rs:21-23`](../src/vendor/realtek/mod.rs#L21-L23 "Running")). This step sends nothing to any other controller
([`mod.rs:4-5`](../src/vendor/realtek/mod.rs#L4-L5 "RTL8821C")). A
patch that cannot be loaded (`Realtek patch not loaded: ...`) gives the
controller back ([`mod.rs:39-46`](../src/vendor/realtek/mod.rs#L39-L46 "RtlError"), [`controller.rs:45-50`](../src/run/controller.rs#L45-L50 "patch")).

## A link

1. Between scans, a new resolvable private address if the last one has
   served 15 minutes ([`rotation.rs:27`](../../nonos_bt_bond/src/rotation.rs#L27 "ROTATE_MS")), given to the controller
   with LE Set Random Address ([`private.rs:17-19`](../src/link/private.rs#L17-L19 "resolvable")).
2. Passive scan, while scanning is on (NBTC SCAN), for at most 10 s ([`find.rs:32`](../src/link/find.rs#L32 "SCAN_MS"),
   [`find.rs:48`](../src/link/find.rs#L48 "scan_passive")).
   A bonded peer is taken the moment it is heard, from directed
   advertising too ([`heard.rs:17-21`](../src/link/heard.rs#L17-L21 "advertisers")). A device with no bond is taken only while
   the pairing window Settings opens (the PAIR of NBTC) is open: the first
   connectable advertiser that names the HID service (0x1812) or a HID
   appearance ([`pick.rs:35-40`](../src/link/pick.rs#L35-L40 "APPEARANCE")), at once while no bond is kept, else after waiting 2 s
   ([`listen.rs:17-29`](../src/link/listen.rs#L17-L29 "listening")).
3. LE Create Connection, from the private address ([`begin.rs:17-19`](../src/link/begin.rs#L17-L19 "link")).
4. A bonded peer is encrypted with the kept key and not paired again. If it
   answers PIN or Key Missing it has dropped the bond: ours is forgotten
   and the next link pairs afresh ([`again.rs:17-21`](../src/link/again.rs#L17-L21 "bonded"), [`again.rs:51-52`](../src/link/again.rs#L51-L52 "KEY_MISSING")).
5. Any other peer: SMP pairing at once ([`open.rs:17-19`](../src/link/open.rs#L17-L19 "session")), LE Secure Connections only
   ([`start.rs:32-33`](../../nonos_bt_smp/src/pairing/start.rs#L32-L33 "Secure")). This
   host offers its IRK and public identity, so the peer can resolve its
   later addresses ([`private.rs:20-21`](../src/link/private.rs#L20-L21 "Peers")). A passkey to show goes to Settings; digits to type and
   numbers to confirm wait for the answer of the user from Settings ([`user.rs:17-19`](../src/link/user.rs#L17-L19 "pairing")), as long as the
   30 s timer of SMP allows ([`timers.rs:17-18`](../src/link/timers.rs#L17-L18 "timers")). One pairing closes the window
   ([`tell.rs:32-37`](../src/nbtc/tell.rs#L32-L37 "pairing")).
6. LE Enable Encryption with the derived key, then the identity keys
   ([`encrypt.rs:17-18`](../src/link/encrypt.rs#L17-L18 "Encrypting")). The bond is kept ([`paired.rs:17-19`](../src/link/paired.rs#L17-L19 "bond")).
7. HID over GATT, Boot Protocol; input to the input ring ([`att.rs:17-20`](../src/link/att.rs#L17-L20 "ATT")). Keys are posted
   only from a bond the passkey of the user protected; pointer motion and buttons
   are posted from any link, since a mouse can only pair by Just Works ([`post.rs:17-23`](../src/link/post.rs#L17-L23 "Keys")).
8. Then the Battery Service: each Battery Level is read, and followed by
   notification where the device offers it ([`cell.rs:17-18`](../../nonos_bt_hogp/src/host/cell.rs#L17-L18 "Battery")). Each level is
   logged ([`env.rs:52-54`](../src/run/env.rs#L52-L54 "battery")). A battery the capsule
   cannot read ends nothing ([`battery.rs:21-22`](../../nonos_bt_hogp/src/host/battery.rs#L21-L22 "Whatever")).
9. Requests from the peer are answered meanwhile, among them connection timing it asks for, applied with LE
   Connection Update when accepted ([`acl.rs:54-56`](../src/link/acl.rs#L54-L56 "Connection")).

A link that ends from the side of the peer needs nothing more. One
this host gave up on is ended with Disconnect, and the next look waits 30 s
([`ended.rs:17-19`](../src/run/ended.rs#L17-L19 "link"), [`ended.rs:31`](../src/run/ended.rs#L31 "BACK_OFF_MS")). Among the reasons: a 30 s
pairing or ATT timer ([`timers.rs:17-18`](../src/link/timers.rs#L17-L18 "timers")), a PDU that found no ACL buffer for 32 s
([`alive.rs:30`](../src/link/alive.rs#L30 "CREDIT_MS")), the controller giving the handle of the link to another
([`stray.rs:17-23`](../src/link/stray.rs#L17-L23 "Connection")).
