# capsule_driver_ac97

## Role

`capsule_driver_ac97` drives the Intel 82801AA (ICH) AC'97 audio controller (PCI 8086:2415) and the codec on its link: QEMU `AC97` and VirtualBox AC'97.
It plays what the audio server mixes, at 48 kHz, 16-bit stereo, and serves the same `NHDA` wire as the HD Audio driver, so the audio server reaches either one with the same code ([`userland/capsule_driver_ac97/src/protocol/mod.rs:17-19`](src/protocol/mod.rs#L17-L19 "driver.hda0")).

```text
audio.server --NHDA (write PCM, start, stop, output status)--> driver.ac97_0
                                                                   |
                         queue -> four 8 KiB periods in DMA <- refill on the
                         the position of the engine; 32 descriptors loop over them
```

## Devices taken and refused

| Test | Value | Source |
|---|---|---|
| Vendor, device | 0x8086, 0x2415 | [`userland/capsule_driver_ac97/src/constants/pci.rs:22-23`](src/constants/pci.rs#L22-L23 "ICH_AC97_DEVICE_ID") |
| Bus | PCI | [`userland/capsule_driver_ac97/src/discover.rs:50`](src/discover.rs#L50 "BUS_KIND_PCI") |
| BAR 0 (mixer, NAM) | port I/O, at least 0x80 ports | [`userland/capsule_driver_ac97/src/constants/pci.rs:32`](src/constants/pci.rs#L32 "NAM_MIN_PORTS") |
| BAR 1 (bus master, NABM) | port I/O, at least 0x38 ports | [`userland/capsule_driver_ac97/src/constants/pci.rs:33`](src/constants/pci.rs#L33 "NABM_MIN_PORTS") |

The later ICH parts share the layout but add 20-bit and six channel modes and memory windows, so they are left alone ([`userland/capsule_driver_ac97/src/constants/pci.rs:17-20`](src/constants/pci.rs#L17-L20 "memory windows")).
Discovery reads at most 128 device records and takes the first match ([`userland/capsule_driver_ac97/src/discover.rs:24`](src/discover.rs#L24 "MAX_DEVICES"), [`userland/capsule_driver_ac97/src/discover.rs:37`](src/discover.rs#L37 "is_match")).

## Spawn and authority

The kernel spawns the capsule only when the hardware inventory holds an `AudioAc97` function, and before the audio server, which looks its sink up once ([`src/userspace/init/spawn_plan/vm/audio.rs:17-19`](../../src/userspace/init/spawn_plan/vm/audio.rs#L17-L19 "audio server"), [`src/userspace/init/spawn_plan/vm/audio.rs:29`](../../src/userspace/init/spawn_plan/vm/audio.rs#L29 "AudioAc97")).
It runs as `driver.ac97_0` on service port 4282, reply port 4283 ([`src/hardware/ac97_capsule/spawn.rs:35-38`](../../src/hardware/ac97_capsule/spawn.rs#L35-L38 "SERVICE_PORT")).
The registry holds the endpoint to `audio.server` alone ([`src/services/registry/held_table.rs:55`](../../src/services/registry/held_table.rs#L55 "driver.ac97_0")), the broker scopes its claims to 8086:2415 ([`src/hardware/broker/scope_table.rs:60`](../../src/hardware/broker/scope_table.rs#L60 "driver.ac97_0")), and Safe Mode does not start it ([`src/kernel_core/process_spawn/capsule_spawn/runner/profile_refuse.rs:26`](../../src/kernel_core/process_spawn/capsule_spawn/runner/profile_refuse.rs#L26 "driver.ac97_0")).

Capabilities: `IPC`, `Memory`, `Driver`, `DeviceEnum`, `Dma`, `Pio` ([`src/hardware/ac97_capsule/spawn.rs:57-63`](../../src/hardware/ac97_capsule/spawn.rs#L57-L63 "requested_caps")), required mask `0x198018`, optional `0x100` for debug ([`tools/nix/capsules.json:3312-3313`](../../tools/nix/capsules.json#L3312-L3313 "required_caps")).
No `Mmio` and no `Irq`: the windows are ports and the driver polls ([`src/hardware/ac97_capsule/spawn.rs:55-56`](../../src/hardware/ac97_capsule/spawn.rs#L55-L56 "no Irq")).

## What it owns

- The claim and one port grant per window, each refused if shorter than the minimum above ([`userland/capsule_driver_ac97/src/setup/claim.rs:55-58`](src/setup/claim.rs#L55-L58 "NABM_BAR"), [`userland/capsule_driver_ac97/src/setup/claim.rs:67`](src/setup/claim.rs#L67 "port_count")).
- One coherent DMA grant below 4 GiB: the descriptor list in the first page, the 32 KiB sample ring at offset 0x1000, 36 KiB in all ([`userland/capsule_driver_ac97/src/constants/ring.rs:24-29`](src/constants/ring.rs#L24-L29 "GRANT_BYTES")). A grant placed past 4 GiB or shorter than asked is given back ([`userland/capsule_driver_ac97/src/setup/dma.rs:33`](src/setup/dma.rs#L33 "fits_32")).
- A 64 KiB PCM queue on the heap ([`userland/capsule_driver_ac97/src/audio/queue.rs:20`](src/audio/queue.rs#L20 "QUEUE_BYTES")).

## Bring-up, in order

1. Claim, then set Bus Master and Interrupt Disable and clear Memory Space in the command register ([`userland/capsule_driver_ac97/src/setup/claim.rs:33-37`](src/setup/claim.rs#L33-L37 "COMMAND_MASK")).
2. Port grants on BAR 0 and BAR 1, then the DMA grant ([`userland/capsule_driver_ac97/src/setup/sequence.rs:32-36`](src/setup/sequence.rs#L32-L36 "dma::map")).
3. Stop the PCM out engine in case firmware left it running ([`userland/capsule_driver_ac97/src/setup/sequence.rs:44`](src/setup/sequence.rs#L44 "engine::stop")).
4. AC-link cold reset with the link on, two channels and interrupts off, a 1 ms pulse, then wait up to 1000 ms for the primary codec ready bit ([`userland/capsule_driver_ac97/src/codec/link.rs:30-32`](src/codec/link.rs#L30-L32 "CODEC_READY_MS"), [`userland/capsule_driver_ac97/src/codec/link.rs:35-40`](src/codec/link.rs#L35-L40 "GS_PCR")).
5. Codec reset, then up to 500 ms for the DAC, mixer and Vref ready bits ([`userland/capsule_driver_ac97/src/codec/reset.rs:27`](src/codec/reset.rs#L27 "POWER_READY_MS"), [`userland/capsule_driver_ac97/src/codec/reset.rs:38-41`](src/codec/reset.rs#L38-L41 "PD_PLAYBACK_READY")). A vendor id of FFFF:FFFF means the window is not decoded and fails the step ([`userland/capsule_driver_ac97/src/codec/reset.rs:44-46`](src/codec/reset.rs#L44-L46 "0xFFFF")).
6. Variable rate off, so the DAC runs at the 48 kHz of the link ([`userland/capsule_driver_ac97/src/codec/reset.rs:50`](src/codec/reset.rs#L50 "EXT_VRA")).
7. Outputs muted, and the 32 descriptors written ([`userland/capsule_driver_ac97/src/setup/sequence.rs:49-51`](src/setup/sequence.rs#L49-L51 "engine::fill")).

Each codec register access first polls the codec access semaphore for at most 2 ms, then goes ahead, as Linux intel8x0 does ([`userland/capsule_driver_ac97/src/regs/mixer.rs:28`](src/regs/mixer.rs#L28 "SEMAPHORE_MS")).
A refused port read returns 0, which every wait reads as "not yet" ([`userland/capsule_driver_ac97/src/regs/port.rs:35-37`](src/regs/port.rs#L35-L37 "pio_read_into")).

## Data path and bounds

The ring is 4 periods of 8 KiB, each 2048 frames or about 43 ms ([`userland/capsule_driver_ac97/src/constants/ring.rs:17-20`](src/constants/ring.rs#L17-L20 "2048 frames"), [`userland/capsule_driver_ac97/src/constants/ring.rs:26-27`](src/constants/ring.rs#L26-L27 "PERIOD_BYTES")).
Descriptor `i` names period `i % 4` with the buffer underrun policy set to send zeros and no completion interrupt ([`userland/capsule_driver_ac97/src/engine/bdl.rs:26-29`](src/engine/bdl.rs#L26-L29 "BD_BUP")).
On every look the driver reads the current index and pulls the last valid index to 31 entries ahead, so the engine never reaches it while the driver polls; a halted engine restarts on that write ([`userland/capsule_driver_ac97/src/engine/position.rs:29-33`](src/engine/position.rs#L29-L33 "LVI_LAG")).
Every period the engine finished since the last look is refilled from the queue, with zeros where the queue runs short; the period in play is never written ([`userland/capsule_driver_ac97/src/server/refill.rs:28-39`](src/server/refill.rs#L28-L39 "pop_into")).
A full period counts as played; a short one after audio flowed counts as one underrun per dry spell; a short one before any audio is idle ([`userland/capsule_driver_ac97/src/audio/periods.rs:47-59`](src/audio/periods.rs#L47-L59 "Underrun")).

The serve loop refills, then waits up to 5 ms for a request and serves up to 16 queued requests with a 1 ms wait each before the next refill ([`userland/capsule_driver_ac97/src/server/runner.rs:34-36`](src/server/runner.rs#L34-L36 "DRAIN_MAX"), [`userland/capsule_driver_ac97/src/server/runner.rs:42-57`](src/server/runner.rs#L42-L57 "refill")).

## IPC protocol

`NHDA` (magic 0x4E484441), version 1, 20-byte header, little endian ([`userland/capsule_driver_ac97/src/protocol/header.rs:18-20`](src/protocol/header.rs#L18-L20 "HDR_LEN")).
A reply echoes op, flags and request id, then an `i32` status ([`userland/capsule_driver_ac97/src/protocol/codec.rs:52-64`](src/protocol/codec.rs#L52-L64 "response_header")).

| Op | Value | Effect | Reply |
|---|---|---|---|
| `OP_HEALTHCHECK` | 1 | none | status 0 |
| `OP_WRITE_PCM` | 7 | queue 1 to 4096 bytes of 48 kHz s16le stereo | 0, or -11 while the queue lacks room |
| `OP_STREAM_START` | 8 | ring silenced, engine started, outputs unmuted | 0, or -22 if the box did not reset |
| `OP_STREAM_STOP` | 9 | outputs muted, engine stopped, queue emptied | 0 |
| `OP_OUTPUT_STATUS` | 10 | verdict ready, codec vendor and device, line out | status + 12 bytes |

Sources: ops and status values ([`userland/capsule_driver_ac97/src/protocol/ops.rs:17-26`](src/protocol/ops.rs#L17-L26 "OP_OUTPUT_STATUS")), the chunk limit ([`userland/capsule_driver_ac97/src/protocol/header.rs:23`](src/protocol/header.rs#L23 "MAX_PCM_CHUNK")), the dispatch ([`userland/capsule_driver_ac97/src/server/dispatch.rs:37-48`](src/server/dispatch.rs#L37-L48 "OP_STREAM_START")), the write checks ([`userland/capsule_driver_ac97/src/server/dispatch.rs:57-63`](src/server/dispatch.rs#L57-L63 "E_AGAIN")), start and stop ([`userland/capsule_driver_ac97/src/server/stream.rs:35-61`](src/server/stream.rs#L35-L61 "codec::open")) and the status body ([`userland/capsule_driver_ac97/src/protocol/output.rs:29-41`](src/protocol/output.rs#L29-L41 "OUT_LINE")).
A payload on any op but 7, an empty, oversized or truncated write, or an unknown op answers -22 ([`userland/capsule_driver_ac97/src/server/dispatch.rs:34-35`](src/server/dispatch.rs#L34-L35 "payload_len")).
A frame with a bad magic or version is still answered -22, under the op and id it names, since its sender is blocked until a reply comes ([`userland/capsule_driver_ac97/src/protocol/codec.rs:37-50`](src/protocol/codec.rs#L37-L50 "refused")).
The HD Audio ops for controller info, codec lists and a test tone are refused here ([`userland/capsule_driver_ac97/src/server/dispatch.rs:17-20`](src/server/dispatch.rs#L17-L20 "test tone")).

## Failure, retry and exit codes

Every bring-up step names its failure and gives back the DMA grant, both port grants and the claim ([`userland/capsule_driver_ac97/src/setup/sequence.rs:37-41`](src/setup/sequence.rs#L37-L41 "grants.release"), [`userland/capsule_driver_ac97/src/setup/grants.rs:32-36`](src/setup/grants.rs#L32-L36 "mk_pio_release")).
The shared start retries a failed bring-up with a sleep from 100 ms doubling to 3200 ms, for at most 10000 ms, then logs one line and gives up ([`userland/libc/src/bringup/schedule.rs:23-25`](../libc/src/bringup/schedule.rs#L23-L25 "BRINGUP_MAX_DELAY_MS"), [`userland/libc/src/bringup/deadline.rs:26`](../libc/src/bringup/deadline.rs#L26 "BRINGUP_BUDGET_MS"), [`userland/libc/src/bringup/run.rs:45-52`](../libc/src/bringup/run.rs#L45-L52 "say_gave_up")).

| Code | Meaning | Source |
|---|---|---|
| 1 | heap init failed | [`userland/capsule_driver_ac97/src/main.rs:37`](src/main.rs#L37 "EXIT_HEAP_INIT") |
| 2 | no 8086:2415 controller, nothing claimed | [`userland/libc/src/bringup/policy.rs:31`](../libc/src/bringup/policy.rs#L31 "EXIT_ABSENT") |
| 6 | controller present, every attempt failed | [`userland/libc/src/bringup/policy.rs:34`](../libc/src/bringup/policy.rs#L34 "EXIT_GAVE_UP") |

Once up, the serve loop never returns ([`userland/capsule_driver_ac97/src/server/runner.rs:38`](src/server/runner.rs#L38 "run")).
A start whose box reset times out stops the engine again and leaves the outputs muted ([`userland/capsule_driver_ac97/src/server/stream.rs:42-45`](src/server/stream.rs#L42-L45 "engine::stop")).
Console lines: the codec id at up, the first period played, the first underrun, and totals at stop ([`userland/capsule_driver_ac97/src/say/mod.rs:17-19`](src/say/mod.rs#L17-L19 "first underrun")).

## Images

Built in by the Cargo feature `nonos-capsule-driver-ac97`, carried by the profiles `microkernel-driver-ac97` and `microkernel-full-gui` ([`Cargo.toml:1013-1017`](../../Cargo.toml#L1013-L1017 "microkernel-driver-ac97"), [`Cargo.toml:1272-1310`](../../Cargo.toml#L1272-L1310 "microkernel-full-gui")).

## Testing

`userland/ac97_proofs` includes the shipping driver source by path and answers its port I/O with a model of the 82801AA and a STAC9700 codec as QEMU ac97 does ([`userland/ac97_proofs/src/lib.rs:17-20`](../ac97_proofs/src/lib.rs#L17-L20 "Host proofs"), [`userland/ac97_proofs/src/model/mod.rs:17-20`](../ac97_proofs/src/model/mod.rs#L17-L20 "82801AA")).
The codec model starts with variable rate on at 22.05 kHz, so a driver that leaves it on plays at the wrong rate ([`userland/ac97_proofs/src/model/codec.rs:17-19`](../ac97_proofs/src/model/codec.rs#L17-L19 "22.05 kHz")).

## Parts

- [Contracts, authority, privacy and the runtime lifecycle](docs/contract.md)
- [Release target, evidence, checklists and verification](docs/release.md)
