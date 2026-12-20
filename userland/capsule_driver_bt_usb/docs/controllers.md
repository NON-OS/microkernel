# capsule_driver_bt_usb: the host, the layers, Realtek and a link

This page covers what the capsule needs from the USB host driver, the layers
it is built from, how it brings up a Realtek controller, and how a link to a
device is made.

## What it needs from driver.xhci0 (B-43, applied)

B-43 is what lets this capsule bind anything:
- one slot holds the event endpoint (interrupt IN) and the ACL bulk pair
  together;
- an interrupt read is up to wMaxPacketSize bits 10:0, capped at 64
  octets, and a longer read is `E_INVAL`;
- `OP_BULK_IN_POLL` (0x0014) is dispatched.

Without it, the second endpoint configured is refused, and the capsule
logs `controller not usable: ACL endpoints refused`.

## The layers

| Module | What it does |
|---|---|
| `usb` | Chooses the configuration with the Bluetooth interface (`choose`), arms each event read with the whole packet and never more than 64 octets, takes a reply only up to what was armed and what it holds (`limit`), and gives driver.xhci0 the three endpoints before SET_CONFIGURATION (`bind`). The interrupt operations are 0x0009 and 0x000E (`ops`). The client call is `nonos_usbnet` file, compiled here. |
| `link` | One link, from scan to end, over `nonos_bt_hci`, `nonos_bt_smp` and `nonos_bt_hogp`. It holds no libc call, so the proofs run all of it. |
| `hid` | Input posting. `capsule_driver_usb_hid` keymap, key event, repeat and posting files are compiled here, so a Bluetooth key is posted with the same code, flags, layout and repeat as a USB one. |
| `ring` | The bond store `Keys` over the keyring: OP_STORE, OP_RETRIEVE, OP_DELETE and OP_LIST, with the layouts `capsule_keyring` reads. Its request and answer layouts are pure, so the proofs run them. |
| `nbtc` | NBTC v1, the protocol driver.bt_usb0 answers ([NBTC v1](nbtc.md#nbtc-v1)): the frame, who may ask what, and the board it reads and changes. Pure, so the proofs run all of it. |
| `run` | The clock, log and random source; the desk, whose every wait answers NBTC; the bond store opened; finding the controller on the ports, and the loop of links. |
| `vendor` | the setup of a controller before HCI bring-up, by its USB id: `intel` loads the firmware of an Intel controller, `mediatek` patches an MT7921 or MT7922, `realtek` patches an RTL8821C (below; MediaTek and Intel in [their page](vendors.md)). |
| `firmware` | The RTL8821C patch and config, those of linux-firmware, embedded unmodified and pinned (`firmware/README.md`, `firmware/SHA256SUMS`). |

## A Realtek controller first

A controller on a Realtek USB id (vendor 0x0bda with the Bluetooth class,
or 0x13d3:0x3529, as the btusb.c of Linux v6.12 lists them) whose Read Local
Version names the ROM of the RTL8821C (LMP subversion 0x8821, HCI revision
0x000c, HCI version 8) is given the patch of Realtek before bring-up:
`nonos_bt_rtl` reads its ROM version (vendor command 0xfc6d), takes the
patch for it from `rtl8821c_fw.bin`, appends `rtl8821c_config.bin`, and
sends the whole in 252-octet fragments by vendor command 0xfc20, the last
marked; bring-up HCI Reset follows. A Realtek controller already running a
patch is left as it is. No other controller is sent a vendor command. A
patch that cannot be loaded (`Realtek patch not loaded: ...`) gives the
controller back.

## A link

1. Between scans, a new resolvable private address if the last one has
   served 15 minutes (Vol 3, Part C, Appendix A), given to the controller
   with LE Set Random Address.
2. Passive scan, while scanning is on (NBTC SCAN), for at most 10 s.
   A bonded peer is taken the moment it is heard, from directed
   advertising too, which carries no data to name the HID service by
   (Vol 6, Part B, 2.3.1.2). A device with no bond is taken only while
   the pairing window Settings opens (the PAIR of NBTC) is open: the first
   connectable advertiser that names the HID service (0x1812) or a HID
   appearance, at once while no bond is kept, else after waiting 2 s from
   when it was first heard, so a bonded keyboard waking beside a
   stranger is not passed over for it. The scan is stopped whatever
   happened.
3. LE Create Connection, from the private address.
4. A bonded peer, found by its identity or by the IRK that resolves its
   address, is encrypted with the kept key and not paired again. If it
   answers PIN or Key Missing it has dropped the bond: ours is forgotten
   and the next link pairs afresh.
5. Any other peer: SMP pairing at once, LE Secure Connections only. This
   host offers its IRK and public identity, so the peer can resolve its
   later addresses. A keyboard with no
   display pairs by passkey entry: the capsule gives Settings six digits
   for the user to type, and logs only that a passkey is shown there. A mouse pairs by Just Works.
   A peer that shows digits to type here, or a number to confirm, waits
   for the answer of the user from Settings, as long as the 30 s timer of SMP
   allows. One pairing closes the window.
6. LE Enable Encryption with the derived key, then the identity keys:
   those of the peer, those of then this host. The bond is kept.
7. HID over GATT, Boot Protocol; input to the input ring. Keys are posted
   only from a bond the passkey of the user protected: Just Works needs no one,
   so a device in range that pairs that way and calls itself a keyboard
   could otherwise type into the machine. Its pointer motion and buttons
   are posted, since a mouse can only pair by Just Works.
8. Then the Battery Service: each Battery Level is read, and followed by
   notification where the device offers it. Each level is logged. A level
   is not input, so a Just Works link gives it too. A battery the capsule
   cannot read ends nothing.
9. Requests from the peer are answered meanwhile: its reads of this host
   GAP database, and connection timing it asks for (applied with LE
   Connection Update when it is in range).

A link that ends from the side of the peer goes straight back to step 1. One
this host gave up on (pairing declined, encryption refused, a 30 s
pairing or ATT timer, a PDU that found no ACL buffer for 32 s, the
controller giving the handle of the link to another) is ended with Disconnect,
and the next look waits 30 s.
