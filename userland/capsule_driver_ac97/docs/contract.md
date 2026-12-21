# capsule_driver_ac97: contracts and lifecycle

This page covers the microkernel contract, the interface contract,
authority, privacy and persistence, the runtime lifecycle, the failure
model, the current implemented surface, the wire format, state ownership,
and operating rules.

## Microkernel contract

- `MkDeviceList` finds the controller: 8086:2415 with I/O BARs 0 (mixer,
  at least 0x80 ports) and 1 (bus master, at least 0x38 ports).
- `MkDeviceClaim`; one config update of the command register sets Bus Master
  and Interrupt Disable and clears Memory Space
  (`COMMAND_MASK`, [`userland/capsule_driver_ac97/src/setup/claim.rs:37`](../src/setup/claim.rs#L37 "COMMAND_MASK"),
  [`userland/capsule_driver_ac97/src/setup/claim.rs:52`](../src/setup/claim.rs#L52 "mk_pci_config_update")).
- `MkPioGrant` on BAR0 and BAR1: every register access is a kernel `in` or
  `out` through the grant.
- `MkDmaMap` once, coherent and below 4 GiB: the descriptor list in the
  first page, the 32 KiB sample ring after it.
- No `MkMmioMap`, no `MkIrqBind`: the driver polls the position of the engine.
- `MkIpcRecv` serves `service:4282:driver.ac97_0`; the kernel holds the
  endpoint to `audio.server` alone.

## Interface contract

The PCM sink wire `driver.hda0` serves (`NHDA`, magic 0x4E484441, version 1,
20-byte header), so `audio.server` drives either with the same code:

| Op | Value | Meaning | Reply |
|---|---|---|---|
| `OP_HEALTHCHECK` | 1 | up | status |
| `OP_WRITE_PCM` | 7 | queue up to 4096 bytes of 48 kHz s16le stereo | status, `-11` while full |
| `OP_STREAM_START` | 8 | ring silenced, engine started, outputs opened | status |
| `OP_STREAM_STOP` | 9 | outputs muted, engine stopped, queue emptied | status |
| `OP_OUTPUT_STATUS` | 10 | ready, the vendor of the codec id, line out | status + 12 bytes |

A payload on any op but 7, a short or long write, or any other op is
refused with `-22`. A frame that is not the wire is refused under the op
and id it names.

## Authority

`IPC`, `Memory`, `Driver`, `DeviceEnum`, `Dma`, `Pio`
(`CAPSULE_REQUIRED_CAPS = 0x198018`); `Debug` optional
(`CAPSULE_OPTIONAL_CAPS = 0x100`). No `Mmio`, `Irq` or `Network`.

```text
allowed:   the ICH AC'97 claim, its two port windows, one DMA grant
forbidden: any other device, capture, network, files
```

## Privacy and persistence

Playback only: the driver never starts the PCM in or microphone engines,
so nothing is recorded. Samples live in the queue and the ring until played.

## Runtime lifecycle

Claim, command bits, both port grants, the DMA grant; the PCM out engine
stopped in case firmware left it running; the link cold reset with
interrupts off and two channels, then the ready bit of the primary codec (a
second); the codec reset and its DAC, mixer and Vref ready (half a
second); variable rate off, so the DAC runs at the 48 kHz of the link; outputs
muted; the 32 descriptors written, entry `i` on period `i % 4`, buffer
underrun policy "zeros", no completion interrupt. Serve: between requests
the current index of the engine is read, the last valid index pulled up to
trail it (the list never runs out while the driver looks), and every period
played since the last look refilled from the queue.

## Failure model

Every bring-up step names its failure and gives back the DMA grant, both
port grants and the claim, newest first. A window that is not decoded
reads all ones and is refused at the vendor of the codec id. A box that never
finishes its register reset refuses the bring-up, or the start (outputs
left muted). A driver held off longer than the list lasts finds the engine
halted on its last valid entry; the next look starts it again. A queue that
runs dry plays silence and is counted as one underrun. Bring-up is tried a
bounded number of times (`nonos_libc::start_driver`).

## Current implemented surface

- One output stream, 48 kHz, 16-bit stereo, line out at full level (the
  audio server applies the volume of the user to the samples).
- Polled position, four periods of about 43 ms, three ahead of the engine.

## Wire format

The `NHDA` header as `driver.hda0` reads it; replies echo op, flags and
request id, then an `i32` status; `OP_OUTPUT_STATUS` adds `u32 verdict,
u16 codec_vendor, u16 codec_device, u8 outputs, u8 plugged, u16 reserved`.

## State ownership

The capsule owns the controller, the codec registers, the list and the
ring. The audio server owns the mix and the volume.

## Operating rules

- Mute before the engine stops; open only once it runs.
- Never ask the engine for an interrupt: the driver polls.
- Never touch the PCM in or microphone boxes.
