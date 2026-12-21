# capsule_driver_bt_usb: failures, wire, state and release

This page covers how the capsule fails, what it implements today, its wire
format and state, the rules it runs by, and its release target, evidence and
verification.

## Failure model

Every wait is bounded: a command by the HCI poll budget, a scan by 10 s,
pairing and ATT by their 30 s timers. Data from the peer that does not
parse costs that PDU only. A refused pairing, a refused key or a silent
peripheral ends the link with Disconnect and a 30 s pause. A failed USB
transfer gives the controller back. A failed random draw stops the
capsule rather than pair with guessable keys.

A controller that lies is bounded too:
- **It resets itself.** A Hardware Error, or a Reset it completes
  unasked, ends the link and gives the controller back, to be bound and
  brought up again: `controller given back: controller reset itself`. A
  reset without a word leaves the link quiet. After 10 s with nothing
  from the peer, the controller is asked with Read RSSI whether it still
  has the link, and one that does not has reset.
- **It stops answering.** The next command waits the poll budget, then
  the controller is given back. That includes the check of a quiet link
  and the LE Connection Update a peripheral asked for.
- **It keeps ACL buffers.** A PDU that finds no buffer for 32 s, the
  greatest supervision timeout, ends the link. The buffers the link held
  are free again once it is down.
- **It gives the handle of an open link to another link.** This link ends.
  A link this host never asked for is ended with Disconnect.
- **It floods events.** One is taken a turn, beside the data of the peer, and
  every timer still runs.

- **It says the link is no longer encrypted** (Encryption Change off or
  failed, or a failed key refresh). The link ends, and nothing more is
  sent on it, not even what was already waiting.

However a link ends, every key and button still down goes up. A
controller given back is first told to Reset, so it keeps no link, key
or scan of those of this capsule.

## Current implemented surface

[The layers](controllers.md#the-layers) and [the link](controllers.md#a-link): one controller, one HID device at a time,
Boot Protocol keyboard and mouse.

## Wire format

HCI over USB as Vol 4, Part B, 2 has it: commands as class request 0x20/0
on the default endpoint, events from the interrupt endpoint, ACL data on
the bulk pair, no packet indicator. Toward driver.xhci0, each request
carries its 20-byte header and each reply adds a 4-byte signed status:

```text
magic_le32, version_le16, op_le16, flags_le16, 0_le16, request_id_le32, len_le32
```

## State ownership

`driver.bt_usb0` owns the three endpoints of the bound controller, the HCI
host command and buffer state, and the session of one link: its pairing state,
its keys, its HID host and the keys held down, and the bonds and this
the IRK of the host. driver.xhci0 owns slots,
endpoint contexts, rings and DMA.

## Operating rules

- Keep USB transfer mechanics in driver.xhci0.
- Send no vendor command but the setup of Intel, the pinned setup of MediaTek or
  the patch load of the RTL8821C (`vendor/`); any other controller that needs one
  is refused.
- Pair with LE Secure Connections only; never fall back to legacy pairing.
- Read the HID service only on an encrypted link.
- Bound every length the controller or the peer sends before using it.

## Release target

```text
Bluetooth keyboard -> USB controller -> driver.xhci0 -> driver.bt_usb0 -> input ring
```

Typing in an application with a Bluetooth keyboard, after pairing once.

## Release evidence

Build and host-proof evidence (bt_usb_proofs, 203 tests, among them the
RTL8821C bring-up and a keyboard and a mouse end to end with Settings'
panel; nonos_bt_rtl_proofs, 37; the HCI, SMP and HOGP proofs underneath).
Runtime evidence still needs a QEMU boot of an image that carries it and
a real controller and keyboard (docs/hardware/real-hardware-checklist.md,
the HP with the RTL8821CE).

## Release checklist

- B-43 applied to capsule_driver_xhci (done).
- Capsule builds with zero warnings; clippy clean.
- bt_usb_proofs, nonos_bt_hci_proofs, nonos_bt_smp_proofs and
  nonos_bt_hogp_proofs pass.
- The kernel spawns the capsule (done; its trust set was written at the 0.9.3.5 seal).
- On hardware: `bt-usb: controller up`, `paired`, `HID ready: keyboard`,
  then keys in an application.

## Explicit non-goals today

BR/EDR (Classic) devices, more than one device at a time, Report Protocol
(media keys, wheels, absolute pointers), firmware loading for vendors
other than Intel, MediaTek and the RTL8821C of Realtek, and bonds kept past this boot. The pairing dialog is Settings', over NBTC.

## Verification

`cd userland/bt_usb_proofs && RUST_TEST_THREADS=1 cargo test --release`
(see the proof crates' own counts), and `cd userland/nonos_bt_rtl_proofs && cargo test`; the capsule `cargo build --release`
and `cargo clippy` for x86_64-nonos-user. Not verified under QEMU or on
hardware.
