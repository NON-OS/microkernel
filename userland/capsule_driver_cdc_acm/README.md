# capsule_driver_cdc_acm

Status: wired and signed. The kernel mirror (`src/hardware/cdc_acm_capsule`) embeds and spawns it under `nonos-capsule-driver-cdc-acm` wherever the inventory sees a USB host, after the hub walker ([`src/userspace/init/spawn_plan/drivers_usb.rs:27-31`](../../src/userspace/init/spawn_plan/drivers_usb.rs#L27-L31 "drivers_cdc_acm")). Its trust set is in `nonos-data/trust/capsules`. Only the `microkernel-driver-cdc-acm` build names the feature ([`Cargo.toml:894-902`](../../Cargo.toml#L894-L902 "microkernel-driver-cdc-acm")); `microkernel-full-gui` does not, so no shipped image carries it.

## Role

`driver.cdc_acm0` drives a USB CDC Abstract Control Model function: a USB serial adapter that speaks the class (microcontroller boards, consoles), or the AT command port of a modem. It finds the function on a port of any USB host, root or virtual (behind a hub), and serves one client at a time the bytes of the line, its settings, DTR and RTS, and what the device says of DCD, DSR and line errors.

```text
app.terminal --NACM--> driver.cdc_acm0 --bulk IN/OUT, control--> host --> device
                       driver.cdc_acm0 <--SERIAL_STATE (interrupt IN)-- host
```

The function finding, line coding, notifications, the holder and the read buffer are pure (`src/acm`); the host wire client and the port search are `nonos_usbnet` ([`Cargo.toml:23`](Cargo.toml#L23 "nonos_usbnet")). This capsule adds the client of the notification endpoint (`src/notify.rs`), the binding (`src/bind.rs`), the requests (`src/ops.rs`, `src/control.rs`, `src/session.rs`) and the loop (`src/run.rs`, `src/pump.rs`, `src/gone.rs`).

## What it takes and refuses

A configuration is taken when it holds a communications interface (class 0x02) of subclass 0x02 at alternate 0, whose Union descriptor names a CDC data interface (class 0x0A) with a bulk IN and OUT pair ([`src/acm/function.rs:47-54`](src/acm/function.rs#L47-L54 "find_acm"), [`userland/nonos_usbnet/src/desc/kinds.rs:30-31`](../nonos_usbnet/src/desc/kinds.rs#L30-L31 "CLASS_CDC_DATA")). The capabilities byte of the ACM functional descriptor decides which requests are sent: bit 1 for line coding, control lines and serial state, bit 2 for break ([`src/acm/function.rs:32-33`](src/acm/function.rs#L32-L33 "CAP_BREAK")). The interface protocol is passed to the client; 1 is a modem with AT commands ([`src/acm/function.rs:38-39`](src/acm/function.rs#L38-L39 "protocol")). Any other device is not ours, and its port is not tried again until it changes ([`userland/nonos_usbnet/src/scan/book.rs:59-61`](../nonos_usbnet/src/scan/book.rs#L59-L61 "not_ours")). Vendor serial chips and functions without a Union descriptor are not served.

## How it is found and spawned

| Item | Value |
|---|---|
| Spawn gate | a host family with a driver present, else "no USB host present" ([`src/userspace/init/spawn_plan/drivers_cdc_acm.rs:24-29`](../../src/userspace/init/spawn_plan/drivers_cdc_acm.rs#L24-L29 "no USB host present")) |
| Service | `driver.cdc_acm0` on port 4522, reply port 4523 ([`src/hardware/cdc_acm_capsule/spawn.rs:35-38`](../../src/hardware/cdc_acm_capsule/spawn.rs#L35-L38 "SERVICE_PORT")) |
| Capabilities | IPC and Memory, Debug only in a serial-debug build ([`src/hardware/cdc_acm_capsule/spawn.rs:56-57`](../../src/hardware/cdc_acm_capsule/spawn.rs#L56-L57 "requested_caps")); `CAPSULE_REQUIRED_CAPS` 0x18 ([`Capsule.mk:18`](Capsule.mk#L18 "CAPSULE_REQUIRED_CAPS")) |
| Who may send | `app.terminal` only, by the held table of the kernel ([`src/services/registry/held_table.rs:52-53`](../../src/services/registry/held_table.rs#L52-L53 "app.terminal")) |
| Hosts | every USB host, fastest first; it is on the client list of each ([`src/services/registry/held_lists.rs:38`](../../src/services/registry/held_lists.rs#L38 "driver.cdc_acm0")) |

The search runs every 1000 ms while nothing is bound ([`src/run.rs:37`](src/run.rs#L37 "SEARCH_MS"), [`src/run.rs:69-71`](src/run.rs#L69-L71 "scanner")). A port that fails is tried 3 times, then left until it changes ([`userland/nonos_usbnet/src/scan/book.rs:28`](../nonos_usbnet/src/scan/book.rs#L28 "TRIES")); every port decided against is tried again after 1 minute, doubling to at most 30 minutes ([`userland/nonos_usbnet/src/scan/backoff.rs:26-31`](../nonos_usbnet/src/scan/backoff.rs#L26-L31 "retry_after_ms")). Ports another class driver claimed are skipped ([`userland/nonos_usbnet/src/scan/book.rs:51`](../nonos_usbnet/src/scan/book.rs#L51 "owner")).

## Bring-up steps

1. `heap_init`; on failure exit 1 ([`src/main.rs:44-46`](src/main.rs#L44-L46 "heap_init")).
2. Bulk pipes given to the host, then `SET_CONFIGURATION` ([`src/bind.rs:41-46`](src/bind.rs#L41-L46 "configure_bulk")).
3. `SET_INTERFACE` on the data interface when its alternate is not 0 ([`src/bind.rs:47-51`](src/bind.rs#L47-L51 "set_interface")).
4. A transfer ring for the notification endpoint; if the host refuses it the line still moves bytes and only the line state goes unseen ([`src/bind.rs:52-57`](src/bind.rs#L52-L57 "notification endpoint refused")).
5. 115200 8N1 where the device takes line coding ([`src/bind.rs:58-62`](src/bind.rs#L58-L62 "DEFAULT"), [`src/acm/line.rs:41`](src/acm/line.rs#L41 "DEFAULT")). DTR and RTS stay down until a client opens the line ([`src/bind.rs:20-21`](src/bind.rs#L20-L21 "DTR and RTS stay down")).

## NACM wire

A 20-byte header (magic 0x4E41_434D "NACM", version 1, op at byte 6, request id at byte 12, payload length at byte 16), then the body; a reply payload starts with a 4-byte status ([`src/wire.rs:20-22`](src/wire.rs#L20-L22 "MAGIC")). A message with the wrong magic or version, or a body shorter than its header names, gets no reply ([`src/frame.rs:26-33`](src/frame.rs#L26-L33 "decode")). Messages from the capsule itself or from sender 0 are dropped ([`src/run.rs:52`](src/run.rs#L52 "from")).

| Op | Code | Body | Reply data |
|---|---|---|---|
| `OP_HEALTHCHECK` | 1 | empty | none |
| `OP_OPEN` | 2 | empty | vendor u16, product u16, protocol u8, capabilities u8, 2 zero bytes; DTR and RTS raised |
| `OP_CLOSE` | 3 | empty | none; DTR and RTS dropped, unread bytes forgotten |
| `OP_WRITE` | 4 | 1 to 4000 bytes | `taken` u32, what the device took |
| `OP_READ` | 5 | `most` u16 | up to `most` bytes, at most 4000 |
| `OP_SET_LINE` | 6 | 7 bytes: baud u32, stop u8, parity u8, data u8 | none |
| `OP_SET_CONTROL` | 7 | `lines` u16: bit 0 DTR, bit 1 RTS | none |
| `OP_STATUS` | 8 | empty | state u16, 2 zero bytes, queued u32 |
| `OP_BREAK` | 9 | `ms` u16; 0xFFFF holds the break until a break of 0 | none |

Sources: [`src/wire.rs:24-44`](src/wire.rs#L24-L44 "CHUNK"), [`src/ops.rs:48-65`](src/ops.rs#L48-L65 "OP_WRITE"), [`src/acm/line.rs:69-71`](src/acm/line.rs#L69-L71 "send_break"). A line coding is refused unless baud is above 0, stop is 0 to 2, parity 0 to 4 and data bits 5 to 8 or 16 ([`src/acm/line.rs:44-46`](src/acm/line.rs#L44-L46 "valid")).

| Status | Value | When |
|---|---|---|
| `E_PERM` | -1 | an op other than OPEN or HEALTHCHECK from a peer that does not hold the line ([`src/acm/owner.rs:42-47`](src/acm/owner.rs#L42-L47 "E_PERM")) |
| `E_BUSY` | -16 | OPEN while another live peer holds the line ([`src/acm/owner.rs:31-33`](src/acm/owner.rs#L31-L33 "E_BUSY")) |
| `E_NODEV` | -19 | no line bound ([`src/ops.rs:33`](src/ops.rs#L33 "E_NODEV")) |
| `E_INVAL` | -22 | a wrong body length, an unknown op, or a request the capabilities byte does not allow ([`src/control.rs:27-29`](src/control.rs#L27-L29 "E_INVAL")) |
| `E_IO` | -5 | the host refused the transfer ([`src/control.rs:30`](src/control.rs#L30 "E_IO")) |

## Data paths and bounds

- Receive: only while a client holds the line, a bulk IN read of 4096 bytes is armed only when it fits whole in the 16 KiB buffer; a client that falls behind leaves the bytes in the device and none is dropped here ([`src/pump.rs:29-47`](src/pump.rs#L29-L47 "READ"), [`src/acm/rx.rs:24`](src/acm/rx.rs#L24 "RX_CAP")). A halted IN pipe is cleared and read again on the next look ([`src/pump.rs:41-44`](src/pump.rs#L41-L44 "E_PIPE")).
- The inbox is waited on 5 ms while the line is held, the worst lateness of a received byte, and 1000 ms otherwise ([`src/run.rs:40`](src/run.rs#L40 "HELD_MS"), [`src/run.rs:49`](src/run.rs#L49 "SEARCH_MS")).
- Line state: `SERIAL_STATE` notices of at most 64 bytes are polled on the interrupt IN endpoint; a longer one is refused, never cut ([`src/notify.rs:27-29`](src/notify.rs#L27-L29 "NOTICE_MAX"), [`src/notify.rs:55-57`](src/notify.rs#L55-L57 "E_IO")). A notice about another interface is ignored ([`src/acm/notice.rs:33-42`](src/acm/notice.rs#L33-L42 "serial_state")). DCD and DSR follow the line; break, ring and errors are kept as events until `OP_STATUS` reads them ([`src/acm/notice.rs:55-65`](src/acm/notice.rs#L55-L65 "take")).

## Holder, unplug and failure

OPEN by a new peer clears what a former holder left; if raising DTR and RTS fails for any reason but a device that does not take them, the open is undone ([`src/session.rs:28-42`](src/session.rs#L28-L42 "open")). Once a second the loop asks the kernel whether the holder is alive, and closes the line for a dead one ([`src/run.rs:63-65`](src/run.rs#L63-L65 "mk_pid_alive")). When the bound port is no longer in the connected port list of its host, the holder is let go, the slot is given back, and the port counts a failure ([`src/gone.rs:25-37`](src/gone.rs#L25-L37 "give_back"), [`userland/nonos_usbnet/src/scan/scanner.rs:69-75`](../nonos_usbnet/src/scan/scanner.rs#L69-L75 "lost")). The loop never returns, so the only exit code is 1, for a heap that could not be set up.

## How it is tested

[`cdc_acm_proofs`](../cdc_acm_proofs/README.md) mounts the shipped `src/acm` modules and the NACM framing over the scripted USB bus of `usbnet_proofs`. It models a modem function by its descriptors and transfers, and holds function finding, refusal of endpoints and functional descriptors cut short, line coding, serial state notices against a model of the line, the one-holder rule, the read buffer, and every cut of the NACM header. No device is exercised. Not tested in this release.

## Parts

- [The microkernel and interface contracts, the wire format and authority](docs/contracts.md)
- [The implemented surface, state ownership, operating rules, privacy, the runtime lifecycle and the failure model](docs/runtime.md)
- [The release target, evidence and checklist, and the real hardware bring-up checklist](docs/release.md)

## Explicit non-goals today

No vendor serial chips (FTDI, CP210x, PL2303, CH34x), no devices without a Union descriptor, no more than one line, no encapsulated commands, no MBIM or NCM data for modems.
