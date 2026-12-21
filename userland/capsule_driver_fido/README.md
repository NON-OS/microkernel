# capsule_driver_fido

Status: wired and signed, and held to no one. The kernel mirror (`src/hardware/fido_capsule`) embeds and spawns it under `nonos-capsule-driver-fido` wherever the inventory sees a USB host, after the hub walker ([`src/userspace/init/spawn_plan/drivers_usb.rs:27-34`](../../src/userspace/init/spawn_plan/drivers_usb.rs#L27-L34 "drivers_fido")). Its trust set is in `nonos-data/trust/capsules`. Only the `microkernel-driver-fido` build names the feature ([`Cargo.toml:924-932`](../../Cargo.toml#L924-L932 "microkernel-driver-fido")); `microkernel-full-gui` does not, so no shipped image carries it. Its endpoint is held `KERNEL_ONLY` ([`src/services/registry/held_table.rs:44`](../../src/services/registry/held_table.rs#L44 "KERNEL_ONLY")): it finds a key and says so, and serves nobody until the project names who may ask a key to sign ([`src/run.rs:46-48`](src/run.rs#L46-L48 "held to no client yet")).

## Role

`driver.fido0` drives a FIDO2 security key on CTAPHID, on any USB host port, root or virtual. One client at a time holds the key and passes it CTAP2 requests (command byte and CBOR), getting back the answers of the key. Both pass through unread. The user of the key says yes by touching it; this driver never answers for the key or for its user ([`src/ops.rs:18-19`](src/ops.rs#L18-L19 "never answers for the key")). The requests it sends of its own are INIT, CANCEL, and one authenticatorGetInfo at bind, which needs no credential and no touch ([`src/probe.rs:17-21`](src/probe.rs#L17-L21 "authenticatorGetInfo")).

```text
client --NFID--> driver.fido0 --CTAPHID reports (interrupt OUT)--> host --> key
                 driver.fido0 <--answer / KEEPALIVE (interrupt IN)--- host
```

The CTAPHID framing, reassembly, channel INIT and the request in flight are pure (`src/ctaphid`); the GetInfo reader is `src/getinfo.rs` over a bounded CBOR head reader (`src/cbor`). The application reader of the report descriptor is that of `driver.usb_hid0`, and the holder and framing are those of `driver.cdc_acm0`, mounted by path ([`src/main.rs:26-38`](src/main.rs#L26-L38 "application")). This capsule adds the binding (`src/bind.rs`, `src/take.rs`, `src/up.rs`), the requests (`src/request.rs`, `src/ops.rs`, `src/session.rs`) and the loop (`src/run.rs`, `src/pump.rs`, `src/gone.rs`, `src/search.rs`).

## What it takes and refuses

A candidate is alternate 0 of a HID interface (class 0x03) with an interrupt IN and an interrupt OUT endpoint, each of 64-byte packets ([`src/ctaphid/key.rs:27-58`](src/ctaphid/key.rs#L27-L58 "find_keys")). Its report descriptor, read with `GET_DESCRIPTOR` of up to 256 bytes, must name the FIDO application, usage page 0xF1D0 usage 1 ([`src/take.rs:31-32`](src/take.rs#L31-L32 "FIDO"), [`src/take.rs:72-75`](src/take.rs#L72-L75 "is_fido")). A key whose INIT answer lacks the CBOR capability (a CTAP1-only key) fails the bind with -95 ([`src/up.rs:35-38`](src/up.rs#L35-L38 "a CTAP1-only key")).

The search looks first at free ports, then at devices another driver configured and shares, such as a composite key whose keyboard `driver.usb_hid0` bound ([`src/search.rs:36-38`](src/search.rs#L36-L38 "find")). A shared device is never configured again: only its first configuration is read, only interfaces no other driver holds are looked at, and each candidate is claimed before it is asked and given back if it is not a key ([`src/bind.rs:51-59`](src/bind.rs#L51-L59 "free_keys"), [`src/take.rs:38-50`](src/take.rs#L38-L50 "claim_interface")). An unshared key whose interface the host reports busy is not ours ([`src/take.rs:52-55`](src/take.rs#L52-L55 "E_BUSY")).

## How it is found and spawned

| Item | Value |
|---|---|
| Spawn gate | a host family with a driver present, else "no USB host present" ([`src/userspace/init/spawn_plan/drivers_fido.rs:24-29`](../../src/userspace/init/spawn_plan/drivers_fido.rs#L24-L29 "no USB host present")) |
| Service | `driver.fido0` on port 4526, reply port 4527 ([`src/hardware/fido_capsule/spawn.rs:35-38`](../../src/hardware/fido_capsule/spawn.rs#L35-L38 "SERVICE_PORT")) |
| Capabilities | IPC and Memory, Debug only in a serial-debug build ([`src/hardware/fido_capsule/spawn.rs:56-57`](../../src/hardware/fido_capsule/spawn.rs#L56-L57 "requested_caps")); `CAPSULE_REQUIRED_CAPS` 0x18 ([`Capsule.mk:18`](Capsule.mk#L18 "CAPSULE_REQUIRED_CAPS")) |
| Hosts | every USB host; it is on the client list of each ([`src/services/registry/held_lists.rs:41`](../../src/services/registry/held_lists.rs#L41 "driver.fido0")) |

The search runs every 1000 ms while nothing is bound ([`src/run.rs:36`](src/run.rs#L36 "SEARCH_MS"), [`src/run.rs:70-72`](src/run.rs#L70-L72 "find")), with the try and back-off rules of `nonos_usbnet` ([`userland/nonos_usbnet/src/scan/book.rs:28`](../nonos_usbnet/src/scan/book.rs#L28 "TRIES"), [`userland/nonos_usbnet/src/scan/backoff.rs:26-31`](../nonos_usbnet/src/scan/backoff.rs#L26-L31 "retry_after_ms")).

## Bring-up steps

1. `heap_init`; on failure exit 1 ([`src/main.rs:55-57`](src/main.rs#L55-L57 "heap_init")).
2. `SET_CONFIGURATION` on an unshared device; none on a shared one ([`src/bind.rs:45-48`](src/bind.rs#L45-L48 "set_configuration")).
3. The FIDO interface found and claimed with the host ([`src/take.rs:37-55`](src/take.rs#L37-L55 "is_fido")).
4. Rings for the interrupt IN and OUT endpoints ([`src/up.rs:32-33`](src/up.rs#L32-L33 "configure_interrupt")).
5. CTAPHID_INIT on the broadcast channel with an 8-byte nonce of uptime and a counter, answered within 1000 ms; the answer must echo the nonce and give a channel that is neither broadcast nor zero ([`src/up.rs:26`](src/up.rs#L26 "INIT_MS"), [`src/up.rs:53-57`](src/up.rs#L53-L57 "nonce"), [`src/ctaphid/init.rs:37-46`](src/ctaphid/init.rs#L37-L46 "channel")).
6. authenticatorGetInfo, answered within 1000 ms; the CTAP versions it names, printable ASCII only, go to the log, and a key that gives none is served all the same ([`src/probe.rs:33-51`](src/probe.rs#L33-L51 "INFO_MS")).

## NFID wire

A 20-byte header (magic 0x4E46_4944 "NFID", version 1, op at byte 6, request id at byte 12, payload length at byte 16), then the body; a reply payload starts with a 4-byte status ([`src/wire.rs:20-22`](src/wire.rs#L20-L22 "MAGIC")). Decoding and framing are the NACM code with this magic ([`userland/capsule_driver_cdc_acm/src/frame.rs:26-33`](../capsule_driver_cdc_acm/src/frame.rs#L26-L33 "decode")).

| Op | Code | Body | Reply |
|---|---|---|---|
| `OP_HEALTHCHECK` | 1 | empty | status only |
| `OP_OPEN` | 2 | empty | vendor u16, product u16, caps u8, major u8, minor u8, build u8 |
| `OP_CLOSE` | 3 | empty | a running request cancelled, the key let go |
| `OP_CBOR` | 4 | 1 to 4000 bytes: command byte and CBOR | 0 once sent; `E_BUSY` while one runs |
| `OP_RESULT` | 5 | empty | the answer, status byte and CBOR as the key gave them, once; -11 with the keep-alive status (1 working, 2 waiting for touch) while it runs; -5 with the CTAPHID error code of the key |
| `OP_CANCEL` | 6 | empty | CTAPHID_CANCEL sent; the answer still comes; -22 with nothing running |

Sources: [`src/wire.rs:24-46`](src/wire.rs#L24-L46 "OP_CANCEL"), [`src/ops.rs:42-55`](src/ops.rs#L42-L55 "OP_RESULT"), [`src/ctaphid/job_end.rs:42-52`](src/ctaphid/job_end.rs#L42-L52 "E_AGAIN"). Other statuses: -1 for a peer not holding the key, -16 for OPEN while another live peer holds it ([`userland/capsule_driver_cdc_acm/src/acm/owner.rs:21-22`](../capsule_driver_cdc_acm/src/acm/owner.rs#L21-L22 "E_BUSY")), -19 with no key bound ([`src/ops.rs:33`](src/ops.rs#L33 "E_NODEV")), -22 for a wrong body length or unknown op, -90 for an answer over 4000 bytes ([`src/ops.rs:50`](src/ops.rs#L50 "E_MSGSIZE")), and -110 for a key quiet too long ([`src/ctaphid/job_end.rs:27-33`](src/ctaphid/job_end.rs#L27-L33 "E_TIMEDOUT")).

## CTAPHID framing and bounds

Each message goes out as 64-byte reports: the first carries the channel, the command, a big-endian length and 57 data bytes, each after it a sequence number 0 to 127 and 59 more, so a message is at most 7609 bytes ([`src/ctaphid/frame.rs:24-29`](src/ctaphid/frame.rs#L24-L29 "MESSAGE_MAX")). A report written short is `E_IO` ([`src/ctaphid/talk.rs:32-38`](src/ctaphid/talk.rs#L32-L38 "send")). On the way in, reports of another channel pass by; a continuation out of sequence, a message opened again before the last ended, or a length past 7609 bytes ends the message as broken ([`src/ctaphid/assemble.rs:40-65`](src/ctaphid/assemble.rs#L40-L65 "broken"), [`src/ctaphid/opening.rs:39-49`](src/ctaphid/opening.rs#L39-L49 "opening")). A keep-alive is taken only with one byte of status 1 or 2 ([`src/ctaphid/opening.rs:42-43`](src/ctaphid/opening.rs#L42-L43 "UP_NEEDED")).

While a request runs the inbox waits 5 ms, and up to 16 reports are read per look ([`src/run.rs:39`](src/run.rs#L39 "RUNNING_MS"), [`src/pump.rs:28`](src/pump.rs#L28 "LOOKS")). Each word from the key restarts a 5000 ms quiet deadline ([`src/device.rs:29`](src/device.rs#L29 "QUIET_MS"), [`src/pump.rs:38-40`](src/pump.rs#L38-L40 "QUIET_MS")).

## Holder, unplug and failure

A request that ends without its answer (the key quiet, the holder gone, a new holder) is cancelled on its channel and the channel counted spent; the next request first asks INIT for a new channel, so a late answer is never taken for the next one ([`src/request.rs:27-46`](src/request.rs#L27-L46 "spent"), [`src/request.rs:56-62`](src/request.rs#L56-L62 "send_cancel")). OPEN by a new peer drops whatever the former holder left ([`src/session.rs:26-38`](src/session.rs#L26-L38 "abandon")); a holder the kernel reports dead on the once-a-second check is closed ([`src/run.rs:64-66`](src/run.rs#L64-L66 "mk_pid_alive")). A key gone from the connected list of its host is let go, its slot or claim given back, and its port counted by the search that found it ([`src/gone.rs:25-40`](src/gone.rs#L25-L40 "give_back"), [`src/search.rs:40-46`](src/search.rs#L40-L46 "lost")). The loop never returns; the only exit code is 1, for a heap that could not be set up.

## How it is tested

[`fido_proofs`](../fido_proofs/README.md) mounts the shipped `src/ctaphid` core and drives it over the mock USB bus of `usbnet_proofs` against a key written from the specification. It holds candidate key finding, whole-report sending, channel INIT bound to the nonce, the request job and its keep-alives, keep-alive and channel refusal, the assembler against an independent model over seeded report streams with one lie each, and the GetInfo reader against cut, indefinite and deeply nested CBOR. Not tested in this release.

## Parts

- [The microkernel and interface contracts, the wire format and authority](docs/contract.md)
- [The implemented surface, state, operating rules, privacy, the lifecycle and failures](docs/runtime.md)
- [Release target, evidence, checklists and verification](docs/release.md)

## Explicit non-goals today

No CTAP1/U2F messages (MSG, 83h), no WINK or LOCK, no answers over 4000 bytes, no more than one key, no NFC or BLE. A shared device is read in its first configuration, the one usb_hid0 sets.
