# capsule_driver_bt_usb: the log, NBTC v1 and the contract

This page covers the log lines of the capsule, the NBTC v1 protocol it
answers, and its capabilities and service.

## Log

`bt-usb:` lines: `bonds last for this boot only (Decision 27)`, where
bonds are kept, `started`, `no controller yet; looking each second`,
`Realtek patch loaded: ROM 1, firmware 1975054488, 139 fragments` (or
`Realtek controller runs its own firmware`), `controller up`, `connected`,
`to pair, type the passkey Settings shows on the keyboard, then Enter`, `paired`, `bond kept`, `encrypted with the kept bond`, `HID ready: keyboard mouse`,
`battery 1: 90%` (instances count from 1), `pairing waits on the user, in
Settings`, `link lost` or `link ended:`
with the reason, and `controller given back:` with the reason.

## NBTC v1

the protocol of driver.bt_usb0, on port 4342 with replies on 4343. Its
numbers, header and payload layouts are `nonos_bt_proto`
(`userland/bt_proto`), which Settings reads too. The
frame is that of NNET: a 20-byte header (`magic_le32` "NBTC", `version_le16` 1,
`op_le16`, `flags_le16`, `0_le16`, `request_id_le32`, `len_le32`), then the
payload; a reply carries the same header, a signed status word and its
payload, both counted in `len`. Status: 0, or -2 no such bond, -5 the
store refused, -13 refused to this caller, -16 busy (ask again), -22
malformed.

| Op | Name | Who | Request | Reply |
|---|---|---|---|---|
| 1 | HEALTH | Settings, shell | none | version (2), controller up (1) |
| 2 | LINK | Settings, shell | none | state, flags, bond place (0xFF none) |
| 3 | BATTERY | Settings, shell | none | count, then place, instance, percent each |
| 4 | BONDS | Settings | none | count, then identity type, address (6), authenticated, linked each |
| 5 | FORGET | Settings | identity type, address (6) | none; its link ends |
| 6 | PAIR | Settings | none | none; one device may pair for 60 s |
| 7 | PASSKEY | Settings | none | kind (0 none, 1 show, 2 enter, 3 confirm), digits (4) |
| 8 | ANSWER | Settings | kind, digits (4) | none |
| 9 | SCAN | Settings | 1 on, 0 off | none |

The state of LINK: 0 no controller, 1 idle, 2 scanning, 3 connecting, 4
securing, 5 ready. Its flags, bits 0 to 5: keyboard, mouse, keys post,
scanning on, pairing window open, pairing waiting on the user. A place is
the index of a bond in the list of BONDS. ANSWER answers what PASSKEY says is
asked: ENTER with the digits typed, CONFIRM with 1 for the same and 0
for not, NONE to decline; a passkey shown needs no answer.

The kernel holds driver.bt_usb0 to Settings (`app.settings`, `.1`, `.2`)
and `desktop_shell`; the capsule checks each op again, by the sender
pid against the pid holding each name now, and refuses by default. No
reply carries a key. Identity addresses go to Settings only: the shell
sees places in the bond list, never addresses.

## Contract

Caps `0x10208038` (IPC, Memory, Crypto, DeviceEnum, InputSource,
Keyring), and Debug
(`0x100`) optional for its log. Crypto is for
CryptoHash; pairing draws its key pair and nonces with CryptoRandom, which
every capsule may call, and the capsule stops if a draw fails. Keyring is for its
bonds and its own IRK. Service `driver.bt_usb0` on
port 4342, reply port 4343 (`endpoint.4294967368`), from the reserved range;
it answers NBTC v1 (above).
Proofs: `userland/bt_usb_proofs`.
