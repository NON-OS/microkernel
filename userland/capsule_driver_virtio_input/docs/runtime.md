# capsule_driver_virtio_input: lifecycle, wire and failure

This page covers how a function is brought up and served, the event page,
what fails and what the driver owns.

## Runtime lifecycle

1. `MkDeviceClaim`; `MkPciConfigWrite` with memory decode and the legacy pin off ([`userland/capsule_driver_virtio_input/src/setup/sequence.rs:32-37`](../src/setup/sequence.rs#L32-L37 "pci::DECODE"), [`userland/capsule_driver_virtio_input/src/setup/pci.rs:31-34`](../src/setup/pci.rs#L31-L34 "MASTER")).
2. `MkPciConfigRead` walks the virtio capabilities; `MkMmioMap` maps the common, notify and device configuration regions through the shared transport `userland/nonos_virtio`, no ISR ([`userland/capsule_driver_virtio_input/src/setup/sequence.rs:38-43`](../src/setup/sequence.rs#L38-L43 "map_window")).
3. `MkDmaMap` takes one coherent 4096-byte page; a shorter grant is given back ([`userland/capsule_driver_virtio_input/src/setup/dma.rs:25-35`](../src/setup/dma.rs#L25-L35 "RING_BYTES")).
4. Reset, ACKNOWLEDGE, DRIVER, features VERSION_1 (and ACCESS_PLATFORM when offered, no device feature), FEATURES_OK, event queue 0 at up to 64 entries with no MSI-X vector; the status queue stays off, so no LED is lit ([`userland/capsule_driver_virtio_input/src/init/handshake.rs:17-19`](../src/init/handshake.rs#L17-L19 "ACCESS_PLATFORM"), [`userland/capsule_driver_virtio_input/src/init/handshake.rs:30-46`](../src/init/handshake.rs#L30-L46 "choose_size")).
5. Bus mastering only now, once the device was reset and holds this ring, since a device left live may still hold old ring addresses ([`userland/capsule_driver_virtio_input/src/setup/pci.rs:17-22`](../src/setup/pci.rs#L17-L22 "Bus Master"), [`userland/capsule_driver_virtio_input/src/setup/sequence.rs:55`](../src/setup/sequence.rs#L55 "pci::MASTER")).
6. The `ABS_X` and `ABS_Y` ranges from the configuration, each min and max read under the generation counter; a size below 8 bytes means no axis ([`userland/capsule_driver_virtio_input/src/init/axes.rs:46-56`](../src/init/axes.rs#L46-L56 "stable_read")).
7. Every descriptor aimed at its own 8-byte buffer and offered, `VIRTQ_AVAIL_F_NO_INTERRUPT` set, DRIVER_OK, a kick ([`userland/capsule_driver_virtio_input/src/queue/ring.rs:49-68`](../src/queue/ring.rs#L49-L68 "AVAIL_F_NO_INTERRUPT"), [`userland/capsule_driver_virtio_input/src/setup/ready.rs:29-38`](../src/setup/ready.rs#L29-L38 "driver_ok")).

The boot line names the device (printable bytes, at most 32) and says "absolute pointer" when both axes exist ([`userland/capsule_driver_virtio_input/src/say.rs:34-41`](../src/say.rs#L34-L41 "absolute pointer"), [`userland/capsule_driver_virtio_input/src/constants/cfg.rs:29`](../src/constants/cfg.rs#L29 "NAME_MAX")).

One loop drains the used ring of every function, at most one ring size per pass, offers each buffer again, kicks the device, and sleeps 4 ms when nothing came ([`userland/capsule_driver_virtio_input/src/serve.rs:28-67`](../src/serve.rs#L28-L67 "POLL_MS"), [`userland/capsule_driver_virtio_input/src/constants/queue.rs:32-34`](../src/constants/queue.rs#L32-L34 "POLL_MS")).
A used element whose id is past the ring is skipped; one shorter than 8 bytes is offered again unread ([`userland/capsule_driver_virtio_input/src/serve.rs:47-53`](../src/serve.rs#L47-L53 "EVENT_BYTES")).

## Wire format

Device side: `struct virtio_input_event`, le16 type, le16 code, le32 value ([`userland/capsule_driver_virtio_input/src/events/raw.rs:27-33`](../src/events/raw.rs#L27-L33 "decode")). Host side: the 32-byte `InputEvent` of `abi/wire.toml` `[input.event_v1]` ([`abi/wire.toml:54`](../../../abi/wire.toml#L54 "input.event_v1"), [`userland/capsule_driver_virtio_input/src/post.rs:21-33`](../src/post.rs#L21-L33 "input_event_post")).

| Part | Offset | Size | Source |
|---|---|---|---|
| Descriptor table | 0 | 64 x 16 bytes | [`userland/capsule_driver_virtio_input/src/constants/queue.rs:21-22`](../src/constants/queue.rs#L21-L22 "DESC_OFF") |
| Available ring | 1024 | 6 + 64 x 2 bytes | [`userland/capsule_driver_virtio_input/src/constants/queue.rs:23`](../src/constants/queue.rs#L23 "AVAIL_OFF") |
| Used ring | 2048 | 6 + 64 x 8 bytes | [`userland/capsule_driver_virtio_input/src/constants/queue.rs:24`](../src/constants/queue.rs#L24 "USED_OFF") |
| Event buffers | 3072 | 64 x 8 bytes | [`userland/capsule_driver_virtio_input/src/constants/queue.rs:25-27`](../src/constants/queue.rs#L25-L27 "EVENT_BYTES") |

Compile-time asserts hold each part inside the page ([`userland/capsule_driver_virtio_input/src/constants/queue.rs:37-40`](../src/constants/queue.rs#L37-L40 "RING_BYTES")).

## Failure model

A function that fails after its regions are mapped is reset, then its regions, page and claim given back, and the others run on ([`userland/capsule_driver_virtio_input/src/setup/input.rs:47-58`](../src/setup/input.rs#L47-L58 "abandon")). Each function gets its own bounded schedule, retried for at most 10000 ms ([`userland/capsule_driver_virtio_input/src/main.rs:59-64`](../src/main.rs#L59-L64 "bring_up"), [`userland/libc/src/bringup/deadline.rs:26`](../../libc/src/bringup/deadline.rs#L26 "BRINGUP_BUDGET_MS")).
Exit 1 on a failed heap init, 2 (`EXIT_ABSENT`) with none present, 6 (`EXIT_GAVE_UP`) with none up ([`userland/capsule_driver_virtio_input/src/main.rs:40`](../src/main.rs#L40 "EXIT_HEAP_INIT"), [`userland/capsule_driver_virtio_input/src/main.rs:54-67`](../src/main.rs#L54-L67 "EXIT_GAVE_UP")).

## State ownership

The capsule owns its rings, the gathered report and the keyboard state; the input router owns the cursor and where every event goes.

## Operating rules

- Each function is brought up on its own bounded schedule, and one that
  fails is reset and given back while the others run on.
- Bus mastering is turned on only once the device was reset and holds this
  driver's ring.
- The driver only posts to the kernel input ring; it never drains it, and it
  serves no IPC ops.
- The keyboard layout is read at most once a second, on a key press.
