# capsule_driver_bt_usb: the log, NBTC v2 and the contract

This page covers the log lines of the capsule, the NBTC v2 protocol it
answers, and its capabilities and service.

## Log

`bt-usb:` lines ([`say.rs:23-29`](../src/run/say.rs#L23-L29 "say")):
- `bonds last for this boot only (Decision 27)` and where bonds are kept
  ([`bonds.rs:46-49`](../src/run/bonds.rs#L46-L49 "say"));
- `started, looking for a controller` and
  `no controller yet; looking less often, up to once a minute`
  ([`drive.rs:32-38`](../src/run/drive.rs#L32-L38 "say"));
- `Realtek patch loaded: ROM`, firmware version and fragment count, or
  `Realtek controller runs its own firmware` ([`mod.rs:21-36`](../src/vendor/realtek/mod.rs#L21-L36 "Running"));
- `controller up` ([`controller.rs:66`](../src/run/controller.rs#L66 "controller")), `connected`
  ([`links.rs:82`](../src/run/links.rs#L82 "connected"));
- `to pair, type the passkey Settings shows on the keyboard, then Enter` ([`env.rs:49`](../src/run/env.rs#L49 "pair")),
  `pairing waits on the user, in Settings` ([`env_desk.rs:38`](../src/run/env_desk.rs#L38 "pairing"));
- `paired` ([`paired.rs:29`](../src/link/paired.rs#L29 "paired")), `bond kept` ([`env.rs:68`](../src/run/env.rs#L68 "bond")),
  `encrypted with the kept bond` ([`again.rs:48`](../src/link/again.rs#L48 "encrypted"));
- `HID ready:` with what the device is ([`att.rs:60`](../src/link/att.rs#L60 "HID")), and `battery`, its instance and
  percent ([`env.rs:55-57`](../src/run/env.rs#L55-L57 "battery"));
- `link lost` or `link ended:` with the reason ([`ended.rs:47-49`](../src/run/ended.rs#L47-L49 "link")), and
  `controller given back:` with the reason ([`drive.rs:48`](../src/run/drive.rs#L48 "controller")).

## NBTC v2

The protocol of driver.bt_usb0, on port 4342 with replies on 4343
([Capsule.mk](../Capsule.mk#L16-L17 "CAPSULE_SERVICE_ENDPOINT")). Its
numbers, header and payload layouts are `nonos_bt_proto`
(`userland/bt_proto`, [Cargo.toml](../Cargo.toml#L34 "nonos_bt_proto")), which Settings reads too. The
frame is that of NNET: a 20-byte header (`magic_le32` "NBTC", `version_le16` 2,
`op_le16`, `flags_le16`, `0_le16`, `request_id_le32`, `len_le32`), then the
payload; a reply carries the same header, a signed status word and its
payload ([`header.rs:17-29`](../../bt_proto/src/header.rs#L17-L29 "header")). Status: 0, or -2 no such bond, -5 the
store refused, -13 refused to this caller, -16 busy (ask again), -22
malformed ([`ops.rs:40-45`](../../bt_proto/src/ops.rs#L40-L45 "E_OK")).

| Op | Name | Who | Request | Reply |
|---|---|---|---|---|
| 1 | HEALTH | Settings, shell | none | version (2 octets), controller up (1) ([`ops.rs:21-22`](../../bt_proto/src/ops.rs#L21-L22 "Version"), [`look.rs:27-30`](../src/nbtc/look.rs#L27-L30 "health")) |
| 2 | LINK | Settings, shell | none | state, flags, bond place (0xFF none) ([`ops.rs:24`](../../bt_proto/src/ops.rs#L24 "OP_LINK"), [`look.rs:39-41`](../src/nbtc/look.rs#L39-L41 "LINK")) |
| 3 | BATTERY | Settings, shell | none | count, then place, instance, percent each ([`ops.rs:26`](../../bt_proto/src/ops.rs#L26 "OP_BATTERY"), [`list.rs:31`](../../bt_proto/src/list.rs#L31 "LEVEL_LEN")) |
| 4 | BONDS | Settings | none | count, then identity type, address (6), authenticated, linked, and the name the device advertised (its length, then 29 octets) each ([`ops.rs:28`](../../bt_proto/src/ops.rs#L28 "OP_BONDS"), [`list.rs:30`](../../bt_proto/src/list.rs#L30 "BOND_LEN")) |
| 5 | FORGET | Settings | identity type, address (6) | none; its link ends ([`ops.rs:29-30`](../../bt_proto/src/ops.rs#L29-L30 "Forget")) |
| 6 | PAIR | Settings | none | none; one device may pair for 60 s ([`ops.rs:31-32`](../../bt_proto/src/ops.rs#L31-L32 "PAIR_MS"), [`ops.rs:51`](../../bt_proto/src/ops.rs#L51 "PAIR_MS")) |
| 7 | PASSKEY | Settings | none | kind (0 none, 1 show, 2 enter, 3 confirm), digits (4) ([`ops.rs:59-62`](../../bt_proto/src/ops.rs#L59-L62 "PART_NONE"), [`user.rs:27-31`](../src/nbtc/user.rs#L27-L31 "PASSKEY")) |
| 8 | ANSWER | Settings | kind, digits (4) | none ([`ops.rs:36`](../../bt_proto/src/ops.rs#L36 "OP_ANSWER")) |
| 9 | SCAN | Settings | 1 on, 0 off | none ([`ops.rs:38`](../../bt_proto/src/ops.rs#L38 "OP_SCAN")) |

The state of LINK: 0 no controller, 1 idle, 2 scanning, 3 connecting, 4
securing, 5 ready ([`ops.rs:51-56`](../../bt_proto/src/ops.rs#L51-L56 "NO_CONTROLLER")). Its flags, bits 0 to 5: keyboard, mouse, keys post,
scanning on, pairing window open, pairing waiting on the user ([`look.rs:85-93`](../../bt_proto/src/look.rs#L85-L93 "KEYBOARD")). A place is
the index of a bond in the list of BONDS ([`look.rs:75-76`](../../bt_proto/src/look.rs#L75-L76 "LINK")). ANSWER answers what PASSKEY says is
asked: ENTER with the digits typed, CONFIRM with 1 for the same and 0
for not, NONE to decline; a passkey shown needs no answer ([`user.rs:34-35`](../src/nbtc/user.rs#L34-L35 "ANSWER")).

The kernel holds driver.bt_usb0 to Settings (`app.settings`, `.1`, `.2`)
and `desktop_shell` ([`held_table.rs:33`](../../../src/services/registry/held_table.rs#L33 "BLUETOOTH_PANELS"),
[`src/services/registry/held_lists.rs:100-101`](../../../src/services/registry/held_lists.rs#L100-L101 "BLUETOOTH_PANELS")); the capsule checks each op again, by the sender
pid against the pid holding each name now, and refuses by default ([`who.rs:17-21`](../src/nbtc/who.rs#L17-L21 "Who"),
[`who.rs:50-57`](../src/nbtc/who.rs#L50-L57 "may")). No reply carries a key. Identity addresses go to Settings only: the shell
sees the link state and battery levels, never addresses ([`who.rs:20-21`](../src/nbtc/who.rs#L20-L21 "Settings")).

## Contract

Caps `0x10208038` (IPC, Memory, Crypto, DeviceEnum, InputSource,
Keyring), and Debug (`0x100`) optional for its log ([Capsule.mk](../Capsule.mk#L18-L19 "IPC"),
[Capsule.mk](../Capsule.mk#L30-L31 "Debug")). Crypto is for
CryptoHash; pairing draws its key pair and nonces with CryptoRandom, which
every capsule may call, and the capsule stops if a draw fails ([Capsule.mk](../Capsule.mk#L20-L22 "Crypto")). Keyring is for its
bonds and its own IRK ([Capsule.mk](../Capsule.mk#L24 "Keyring")). Service `driver.bt_usb0` on
port 4342, reply port 4343 (`endpoint.4294967368`) ([Capsule.mk](../Capsule.mk#L16-L17 "CAPSULE_SERVICE_ENDPOINT")); it answers NBTC v2 (above).
Proofs: `userland/bt_usb_proofs` ([Cargo.toml](../../bt_usb_proofs/Cargo.toml#L9 "bt_usb_proofs")).
