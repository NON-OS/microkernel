# capsule_driver_usb_mic

Status: wired and signed. The kernel mirror (`src/hardware/usb_mic_capsule`) embeds and spawns it under `nonos-capsule-driver-usb-mic` wherever the inventory sees a USB host, after the hub walker ([`src/userspace/init/spawn_plan/drivers_usb.rs:27-32`](../../src/userspace/init/spawn_plan/drivers_usb.rs#L27-L32 "drivers_usb_mic")). Its trust set is in `nonos-data/trust/capsules`. Only the `microkernel-driver-usb-mic` build names the feature ([`Cargo.toml:925-933`](../../Cargo.toml#L925-L933 "microkernel-driver-usb-mic")); `microkernel-full-gui` does not, so no shipped image carries it ([`docs/hardware/coverage-parts.tsv:43`](../../docs/hardware/coverage-parts.tsv#L43 "in no image")). No capsule holds MicrophoneCapture until the project decides who may capture ([`scripts/check_capture_caps.py:17-21`](../../scripts/check_capture_caps.py#L17-L21 "MicrophoneCapture")). The compositor changes the microphone indicator only for a sender holding that bit ([`userland/compositor/src/display/indicator_rule.rs:46-48`](../compositor/src/display/indicator_rule.rs#L46-L48 "may_indicate")), and this driver never holds it ([`src/hardware/usb_mic_capsule/spawn.rs:54-58`](../../src/hardware/usb_mic_capsule/spawn.rs#L54-L58 "never holds")), so today the indicator is refused and nothing is captured.

## Role

`driver.usb_mic0` captures from a USB Audio 1.0 or 2.0 microphone (that of a headset, that of a webcam, a standalone one) on any USB host port, root or virtual. The kernel never sees a microphone, so this driver is the gate: sound goes only to a peer that holds MicrophoneCapture, while the compositor shows that the microphone is on ([`src/main.rs:16-21`](src/main.rs#L16-L21 "MicrophoneCapture")).

```text
peer --OPEN/START--> usb_mic0 --MkCapCheck(peer, MicrophoneCapture)--> kernel
usb_mic0 --NCMP 0x000A kind 2--> compositor (status 0, or no stream)
usb_mic0 --SET_INTERFACE, rate--> host --> device
usb_mic0 --OP_ISOCH_IN batches--> xhci0 --> ring --> peer READ
```

It shares its class code with `driver.usb_audio0` (`uac/`, `rate.rs`, `xhci/portsc.rs`, `xhci/speed.rs`), and the isoch batch reader and the indicator notice with `driver.uvc0` (`batch.rs`, `indicator.rs`), each mounted by path ([`src/main.rs:28-41`](src/main.rs#L28-L41 "indicator"), [`src/uac/mod.rs:16-35`](src/uac/mod.rs#L16-L35 "capsule_driver_usb_audio")). Its own are the gate (`src/gate.rs`), the capture ring (`src/ring.rs`), the wire (`src/wire.rs`, `src/frame.rs`, `src/ops.rs`, `src/reads.rs`) and the stream (`src/begin.rs`, `src/start.rs`, `src/stream.rs`, `src/xhci/isoch.rs`).

## What it takes and refuses

The first alternate in a configuration that captures is taken: an audio streaming interface (class 0x01, subclass 0x02) of USB Audio 1.0 or 2.0, PCM Format Type I, 48 kHz 16-bit, one or two channels, with an isochronous IN endpoint and no OUT ([`userland/capsule_driver_usb_audio/src/uac/find.rs:26-50`](../capsule_driver_usb_audio/src/uac/find.rs#L26-L50 "find"), [`userland/capsule_driver_usb_audio/src/uac/pick.rs:44-54`](../capsule_driver_usb_audio/src/uac/pick.rs#L44-L54 "chosen"), [`userland/capsule_driver_usb_audio/src/uac/format.rs:21-23`](../capsule_driver_usb_audio/src/uac/format.rs#L21-L23 "RATE_HZ")). The bind fails when the port speed cannot be read, when no whole 48 kHz packet fits the endpoint at its interval, or when a batch with one extra frame per packet would not fit one reply ([`src/bind.rs:43-55`](src/bind.rs#L43-L55 "a batch would not fit one reply")). A device with a playback side is taken by whichever of this driver and `driver.usb_audio0` claims its port first ([`src/bind.rs:18-20`](src/bind.rs#L18-L20 "whichever driver claims its port first")).

## How it is found and spawned

| Item | Value |
|---|---|
| Spawn gate | a host family with a driver present, else "no USB host present" ([`src/userspace/init/spawn_plan/drivers_usb_mic.rs:24-29`](../../src/userspace/init/spawn_plan/drivers_usb_mic.rs#L24-L29 "no USB host present")) |
| Service | `driver.usb_mic0` on port 4520, reply port 4521 ([`src/hardware/usb_mic_capsule/spawn.rs:35-38`](../../src/hardware/usb_mic_capsule/spawn.rs#L35-L38 "SERVICE_PORT")) |
| Capabilities | IPC and Memory, Debug only in a serial-debug build; `CAPSULE_REQUIRED_CAPS` 0x18 ([`Capsule.mk:18`](Capsule.mk#L18 "CAPSULE_REQUIRED_CAPS")) |
| Hosts | every USB host; it is on the client list of each ([`src/services/registry/held_lists.rs:39`](../../src/services/registry/held_lists.rs#L39 "driver.usb_mic0")) |

The search runs every 1000 ms while nothing is bound ([`userland/capsule_driver_usb_mic/src/run.rs:40`](src/run.rs#L40 "SEARCH_MS"), [`src/run.rs:70-72`](src/run.rs#L70-L72 "scanner")), with the try and back-off rules of `nonos_usbnet` ([`userland/nonos_usbnet/src/scan/book.rs:28`](../nonos_usbnet/src/scan/book.rs#L28 "TRIES")).

## Bring-up steps

1. `heap_init`; on failure exit 1 ([`src/main.rs:57-59`](src/main.rs#L57-L59 "heap_init")).
2. At bind: `SET_CONFIGURATION`, then the capture interface at alternate 0, so it takes no bandwidth until a stream starts ([`src/bind.rs:56-61`](src/bind.rs#L56-L61 "set interface 0")).
3. At `OP_START`: the peer asked of the kernel again, the compositor asked to show the indicator, and only then the capture alternate selected, the rate set and the isochronous endpoint configured on the host; a refused step returns the interface to alternate 0 and takes the indicator down ([`src/begin.rs:32-47`](src/begin.rs#L32-L47 "shown_first"), [`src/start.rs:28-39`](src/start.rs#L28-L39 "configure"), [`userland/capsule_driver_uvc/src/indicator.rs:53-62`](../capsule_driver_uvc/src/indicator.rs#L53-L62 "shown_first")).

## NMIC wire

A 20-byte header (magic 0x4E4D_4943 "NMIC", version 1, op at byte 6, request id at byte 12, payload length at byte 16), then the body; a reply payload starts with a 4-byte status ([`src/wire.rs:21-23`](src/wire.rs#L21-L23 "MAGIC"), [`src/frame.rs:26-33`](src/frame.rs#L26-L33 "decode")). Samples are 48 kHz signed 16-bit little-endian, channels interleaved ([`src/wire.rs:18-19`](src/wire.rs#L18-L19 "interleaved")). The inbox buffer holds the header and 64 body bytes ([`userland/capsule_driver_usb_mic/src/run.rs:44`](src/run.rs#L44 "HDR_LEN")).

| Op | Code | Body | Reply data |
|---|---|---|---|
| `OP_HEALTHCHECK` | 1 | empty | none |
| `OP_OPEN` | 2 | empty | vendor u16, product u16, channels u8, 3 zero bytes, rate u32 |
| `OP_START` | 3 | empty | channels u8, 3 zero bytes, rate u32 |
| `OP_READ` | 4 | `most` u16 | `overrun` u32 (bytes lost since the last read), then up to `most` bytes of whole frames, at most 4000 |
| `OP_STOP` | 5 | empty | none |

Sources: [`src/wire.rs:25-36`](src/wire.rs#L25-L36 "CHUNK"), [`src/ops.rs:41-63`](src/ops.rs#L41-L63 "OP_START"), [`src/reads.rs:26-38`](src/reads.rs#L26-L38 "overrun").

| Status | Value | When |
|---|---|---|
| `E_PERM` | -1 | OPEN or START from a peer without MicrophoneCapture, asked every time; START when the indicator is not shown; READ or STOP from a peer that did not start the stream ([`src/gate.rs:35-56`](src/gate.rs#L35-L56 "E_PERM"), [`src/begin.rs:44`](src/begin.rs#L44 "E_PERM")) |
| `E_BUSY` | -16 | START while the stream of another peer runs ([`src/gate.rs:44-45`](src/gate.rs#L44-L45 "E_BUSY")) |
| `E_NODEV` | -19 | no microphone bound ([`src/ops.rs:45`](src/ops.rs#L45 "E_NODEV")) |
| `E_INVAL` | -22 | an unknown op or a wrong body ([`src/ops.rs:63`](src/ops.rs#L63 "E_INVAL")) |

MicrophoneCapture is bit 38 of the capability mask ([`src/gate.rs:26`](src/gate.rs#L26 "MICROPHONE_CAPTURE")). The indicator notice is NCMP op 0x000A with kind 2; anything but a whole NCMP reply with status 0 is a refusal ([`src/notify.rs:24-38`](src/notify.rs#L24-L38 "MICROPHONE"), [`userland/capsule_driver_uvc/src/indicator.rs:41-47`](../capsule_driver_uvc/src/indicator.rs#L41-L47 "shown")).

## Data path and bounds

While streaming the inbox is not waited on, and each `OP_ISOCH_IN` call queues one batch and, once driver.xhci0 holds its depth of them (about 100 ms), collects the oldest, which paces the loop ([`userland/capsule_driver_usb_mic/src/run.rs:50`](src/run.rs#L50 "streaming"), [`src/xhci/isoch.rs:43-47`](src/xhci/isoch.rs#L43-L47 "isoch_in")). A batch is about 8000 microseconds of sound, at most 31 packets and 4032 bytes ([`userland/capsule_driver_usb_audio/src/uac/timing.rs:28-34`](../capsule_driver_usb_audio/src/uac/timing.rs#L28-L34 "BATCH_US")); a reply hands back at most 4034 bytes ([`src/xhci/isoch.rs:30`](src/xhci/isoch.rs#L30 "BATCH_BYTES")). Each packet keeps whole frames up to its share (its interval and one frame); bytes past that are counted as lost ([`src/ring.rs:62-67`](src/ring.rs#L62-L67 "put_packet"), [`src/begin.rs:48-50`](src/begin.rs#L48-L50 "share")). The ring holds 64 KiB, about a third of a second of stereo; a client that falls behind loses the oldest whole frames and is told how many bytes ([`src/ring.rs:25`](src/ring.rs#L25 "RING_CAP"), [`src/ring.rs:47-55`](src/ring.rs#L47-L55 "overrun")).

## Stop, unplug and failure

- Three batches in a row in error stop the stream ([`src/stream.rs:24-33`](src/stream.rs#L24-L33 "LOSSES")).
- A stop returns the interface to alternate 0, tells the compositor the microphone is off, and lets the streamer go ([`userland/capsule_driver_usb_mic/src/stream.rs:56-60`](src/stream.rs#L56-L60 "capture")).
- Once a second, a streamer the kernel reports dead has its stream stopped ([`src/gone.rs:46-51`](src/gone.rs#L46-L51 "reap")).
- A port reported disconnected stops the stream, gives the slot back and counts a failure for the port; a host that does not answer is not taken for the device gone ([`src/gone.rs:29-42`](src/gone.rs#L29-L42 "port_connected")).

The loop never returns; the only exit code is 1, for a heap that could not be set up.

## How it is tested

[`usb_mic_proofs`](../usb_mic_proofs/README.md) mounts the shipped frame, gate and ring modules, the batch reader of `driver.uvc0` and the device models of `usb_audio_proofs`. It holds the capture alternate in USB Audio 1.0 and 2.0 descriptors against a stated rule over seeded configurations with one lie each, the MicrophoneCapture gate asked every time and one streaming peer, the ring losing whole frames and counting them, seeded captured batches against a model of what a sound host keeps, and every cut of the NMIC header. Not tested in this release.

## Parts

- [The microkernel and interface contracts, the wire format and authority](docs/contract.md)
- [The implemented surface, state, operating rules, privacy, the lifecycle and failures](docs/runtime.md)
- [Release target, evidence, checklists and verification](docs/release.md)

## Explicit non-goals today

No rates but 48 kHz, no 24-bit, no more than two channels, no volume or mute controls, no feedback endpoint, no shared-memory path (a read moves 4000 bytes at most), and no isochronous IN on EHCI, OHCI or UHCI.
