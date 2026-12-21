# capsule_driver_ccid

Status: wired and signed, and held to no one. The kernel mirror (`src/hardware/ccid_capsule`) embeds and spawns it under `nonos-capsule-driver-ccid` wherever the inventory sees a USB host, after the hub walker ([`src/userspace/init/spawn_plan/drivers_usb.rs:27-33`](../../src/userspace/init/spawn_plan/drivers_usb.rs#L27-L33 "drivers_ccid")). Its trust set is in `nonos-data/trust/capsules`. Only the `microkernel-driver-ccid` build names the feature ([`Cargo.toml:914-922`](../../Cargo.toml#L914-L922 "microkernel-driver-ccid")); `microkernel-full-gui` does not, so no shipped image carries it. Its endpoint is held `KERNEL_ONLY` ([`src/services/registry/held_table.rs:43`](../../src/services/registry/held_table.rs#L43 "KERNEL_ONLY")): it finds a reader and says so, and serves nobody until the project names the client ([`src/run.rs:47-49`](src/run.rs#L47-L49 "held to no client yet")).

## Role

`driver.ccid0` drives a USB CCID smart-card reader of the APDU kind (a desk reader, a token built-in reader) on any USB host port, root or virtual. One client at a time holds the reader, powers the cards in its slots and passes them command APDUs, getting back response APDUs. The APDUs pass through unread: what they say is the business of the card and the client.

```text
client --NCCD--> driver.ccid0 --PC_to_RDR (bulk OUT)--> host --> reader --> card
                 driver.ccid0 <--RDR_to_PC (bulk IN)--- host
                 driver.ccid0 <--NotifySlotChange (interrupt IN)-- host
```

The reader finding, the bulk messages, the exchange and the slot memory are pure (`src/ccid`); the host wire client and the port search are `nonos_usbnet` ([`Cargo.toml:23`](Cargo.toml#L23 "nonos_usbnet")). The holder and the framing are those of `driver.cdc_acm0`, mounted by path ([`src/main.rs:30-35`](src/main.rs#L30-L35 "owner")). This capsule adds the binding (`src/bind.rs`), the card requests (`src/card.rs`, `src/ops.rs`, `src/session.rs`) and the loop (`src/run.rs`, `src/pump.rs`, `src/gone.rs`).

## What it takes and refuses

| Device | Outcome |
|---|---|
| Interface of class 0x0B at alternate 0, bulk pair, 54-byte class descriptor of type 0x21, `dwFeatures` with short (0x20000) or extended (0x40000) APDU level | bound ([`src/ccid/reader.rs:28-30`](src/ccid/reader.rs#L28-L30 "CLASS_SMART_CARD"), [`src/ccid/class_desc.rs:22-31`](src/ccid/class_desc.rs#L22-L31 "CCID_DESCRIPTOR")) |
| Smart-card interface with no bulk pair or no class descriptor | not ours, reason logged ([`src/ccid/reader.rs:51-54`](src/ccid/reader.rs#L51-L54 "no bulk pair"), [`src/bind.rs:40-43`](src/bind.rs#L40-L43 "reader left")) |
| TPDU or character level reader | not ours, "TPDU or character level reader" ([`src/ccid/reader.rs:57-59`](src/ccid/reader.rs#L57-L59 "TPDU or character level reader")) |

From the class descriptor it keeps the slot count (byte 4) and `dwMaxCCIDMessageLength`, cut to 4096 bytes ([`src/ccid/reader.rs:33`](src/ccid/reader.rs#L33 "MESSAGE_MAX"), [`src/ccid/reader.rs:56-67`](src/ccid/reader.rs#L56-L67 "max_message")). Slots 0 to 63 at most are served ([`src/ccid/slots.rs:25`](src/ccid/slots.rs#L25 "SLOTS"), [`src/ccid/served.rs:24-26`](src/ccid/served.rs#L24-L26 "served")).

## How it is found and spawned

| Item | Value |
|---|---|
| Spawn gate | a host family with a driver present, else "no USB host present" ([`src/userspace/init/spawn_plan/drivers_ccid.rs:24-29`](../../src/userspace/init/spawn_plan/drivers_ccid.rs#L24-L29 "no USB host present")) |
| Service | `driver.ccid0` on port 4524, reply port 4525 ([`src/hardware/ccid_capsule/spawn.rs:35-38`](../../src/hardware/ccid_capsule/spawn.rs#L35-L38 "SERVICE_PORT")) |
| Capabilities | IPC and Memory, Debug only in a serial-debug build ([`src/hardware/ccid_capsule/spawn.rs:56-57`](../../src/hardware/ccid_capsule/spawn.rs#L56-L57 "requested_caps")); `CAPSULE_REQUIRED_CAPS` 0x18 ([`Capsule.mk:18`](Capsule.mk#L18 "CAPSULE_REQUIRED_CAPS")) |
| Hosts | every USB host; it is on the client list of each ([`src/services/registry/held_lists.rs:40`](../../src/services/registry/held_lists.rs#L40 "driver.ccid0")) |

The port search is that of `nonos_usbnet`, run every 1000 ms while nothing is bound ([`src/run.rs:37`](src/run.rs#L37 "SEARCH_MS"), [`src/run.rs:71-73`](src/run.rs#L71-L73 "scanner")): a failing port is tried 3 times ([`userland/nonos_usbnet/src/scan/book.rs:28`](../nonos_usbnet/src/scan/book.rs#L28 "TRIES")), and ports decided against are tried again after 1 minute, doubling to 30 minutes ([`userland/nonos_usbnet/src/scan/backoff.rs:26-31`](../nonos_usbnet/src/scan/backoff.rs#L26-L31 "retry_after_ms")).

## Bring-up steps

1. `heap_init`; on failure exit 1 ([`src/main.rs:47-49`](src/main.rs#L47-L49 "heap_init")).
2. Bulk pipes given to the host, then `SET_CONFIGURATION` ([`src/bind.rs:45-50`](src/bind.rs#L45-L50 "configure_bulk")).
3. The interrupt IN endpoint configured for slot changes; if the host refuses it the reader still answers and only a card swapped between two STATUS requests goes unseen ([`src/bind.rs:51-56`](src/bind.rs#L51-L56 "swaps unseen")).

## NCCD wire

A 20-byte header (magic 0x4E43_4344 "NCCD", version 1, op at byte 6, request id at byte 12, payload length at byte 16), then the body; a reply payload starts with a 4-byte status ([`src/wire.rs:20-22`](src/wire.rs#L20-L22 "MAGIC")). Decoding and framing are the NACM code with this magic ([`userland/capsule_driver_cdc_acm/src/frame.rs:26-33`](../capsule_driver_cdc_acm/src/frame.rs#L26-L33 "decode")).

| Op | Code | Body | Reply data |
|---|---|---|---|
| `OP_HEALTHCHECK` | 1 | empty | none |
| `OP_OPEN` | 2 | empty | vendor u16, product u16, max_slot u8, 3 zero bytes, features u32 |
| `OP_CLOSE` | 3 | empty | none; every slot this holder powered is powered off |
| `OP_POWER_ON` | 4 | slot u8 | the ATR of the card, 2 to 33 bytes |
| `OP_POWER_OFF` | 5 | slot u8 | none |
| `OP_STATUS` | 6 | slot u8 | icc u8, changed u8, 2 zero bytes |
| `OP_TRANSMIT` | 7 | slot u8, 3 zero bytes, one command APDU; 5 to 4000 bytes in all | the response APDU |

Sources: [`src/wire.rs:24-40`](src/wire.rs#L24-L40 "OP_TRANSMIT"), [`src/ops.rs:48-66`](src/ops.rs#L48-L66 "XFR_BLOCK"), [`src/ccid/atr.rs:22-27`](src/ccid/atr.rs#L22-L27 "atr_fits"). A command APDU is therefore at most 3996 bytes, and also at most `dwMaxCCIDMessageLength` less the 10-byte message header ([`src/card.rs:39-41`](src/card.rs#L39-L41 "max_message")). `icc` is 0 for a card present and active, 1 present and not active, 2 no card ([`src/ccid/reply.rs:38-40`](src/ccid/reply.rs#L38-L40 "icc")).

| Status | Value | When |
|---|---|---|
| `E_PERM` | -1 | any op but OPEN or HEALTHCHECK from a peer not holding the reader ([`userland/capsule_driver_cdc_acm/src/acm/owner.rs:42-47`](../capsule_driver_cdc_acm/src/acm/owner.rs#L42-L47 "E_PERM")) |
| `E_BUSY` | -16 | OPEN while another live peer holds it ([`userland/capsule_driver_cdc_acm/src/acm/owner.rs:31-33`](../capsule_driver_cdc_acm/src/acm/owner.rs#L31-L33 "E_BUSY")) |
| `E_NODEV` | -19 | no reader bound ([`src/ops.rs:34`](src/ops.rs#L34 "E_NODEV")) |
| `E_INVAL` | -22 | wrong body length, unknown op, a slot not served, a message past the reader limit ([`src/card.rs:39-41`](src/card.rs#L39-L41 "E_INVAL")) |
| `E_IO` | -5 | the reader failed the command, with `bError u8, icc u8` as data; an ATR of the wrong length; a wrong answer kind ([`src/ops.rs:18-20`](src/ops.rs#L18-L20 "bError"), [`src/card.rs:53-57`](src/card.rs#L53-L57 "Failed")) |
| `E_MSGSIZE` | -90 | a response longer than 4000 bytes ([`src/ops.rs:68`](src/ops.rs#L68 "E_MSGSIZE")) |
| `E_TIMEDOUT` | -110 | no answer in time ([`src/ccid/exchange.rs:31-32`](src/ccid/exchange.rs#L31-L32 "E_TIMEDOUT")) |

## The exchange and its bounds

One command is in flight at a time. Each command is a 10-byte header and its data, under a sequence number that wraps ([`src/ccid/msg.rs:24-42`](src/ccid/msg.rs#L24-L42 "command"), [`src/device.rs:44-47`](src/device.rs#L44-L47 "next_seq")). The answer is polled every 1 ms and waited on for 3000 ms, the wait starting again after each time extension, up to 64 extensions ([`src/card.rs:29-31`](src/card.rs#L29-L31 "WAIT_MS"), [`src/ccid/exchange.rs:31`](src/ccid/exchange.rs#L31 "EXTENSIONS")). Each bulk IN transfer is one message: an answer whose `dwLength` runs past what came is passed over, never joined to the next, and one past the message limit is `E_IO`; an answer for another slot or sequence is let go; a halted pipe is cleared ([`src/ccid/exchange.rs:42-74`](src/ccid/exchange.rs#L42-L74 "halted"), [`src/ccid/reply.rs:61-67`](src/ccid/reply.rs#L61-L67 "whole")).

Slot changes: while the reader is held the inbox waits 20 ms, the worst lateness of a slot change ([`src/run.rs:40`](src/run.rs#L40 "HELD_MS")). `NotifySlotChange` notices of at most 64 bytes mark the slots they say changed, kept until the next `OP_STATUS` of that slot ([`src/pump.rs:25-33`](src/pump.rs#L25-L33 "NOTICE_MAX"), [`src/ccid/slots.rs:35-49`](src/ccid/slots.rs#L35-L49 "take_changed")).

## Holder, unplug and failure

OPEN by a new peer powers off every slot a former holder left powered and forgets the changes before it ([`src/session.rs:28-41`](src/session.rs#L28-L41 "forget_changes")). CLOSE, and a holder the kernel reports dead on the once-a-second check, power off every slot it powered ([`src/session.rs:43-54`](src/session.rs#L43-L54 "power_off"), [`src/run.rs:65-67`](src/run.rs#L65-L67 "mk_pid_alive")). A slot is marked powered even when its ATR is refused, so CLOSE powers it off again ([`src/ops.rs:53-56`](src/ops.rs#L53-L56 "atr_fits")). When the bound port leaves the connected list of its host, the holder is let go, the slot memory reset, the USB slot given back and the port counts a failure ([`src/gone.rs:26-39`](src/gone.rs#L26-L39 "give_back")). The loop never returns; the only exit code is 1, for a heap that could not be set up.

## How it is tested

[`ccid_proofs`](../ccid_proofs/README.md) mounts the shipped `src/ccid` core over the scripted USB bus of `usbnet_proofs`. Seeded sweeps generate reader descriptors and readers that lie (overlong answers, bad status, time extensions, halts), each held to a small independent model; it covers reader finding, message framing, ATR length, late and cut answers, time extension bounds, and the slot change memory. A fuzz crate drives any descriptors and transfers. Not tested in this release.

## Parts

- [The microkernel and interface contracts, the wire and authority](docs/contracts.md)
- [The implemented surface, state, rules, lifecycle, failures and release](docs/runtime.md)

## Explicit non-goals today

No TPDU or character readers (T=0 and T=1 done on the host), no PIN pad (Secure, 69h), no escape commands, no abort (control request ABORT), no clock or data-rate setting, no more than one command in flight, no more than one reader.
