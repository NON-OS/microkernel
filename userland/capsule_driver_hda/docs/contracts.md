# capsule_driver_hda: contracts, authority and privacy

What `capsule_driver_hda` asks of the kernel, the interface it serves, the authority it holds and what it keeps; part of [capsule_driver_hda](../README.md).

## Microkernel contract

The capsule uses only Mk and broker calls:

- `MkDeviceList` finds every PCI function of class 0x04, subclass 0x03, and
  Intel subclass 0x01 (Skylake and later with the DSP enabled), with an MMIO
  BAR0, chipset controllers before graphics ones; it also notes an AMD audio
  coprocessor (class 0x0480) and an Intel SST engine (Haswell and Broadwell
  ULT ADSP 8086:9c36 and 9cb6, Atom LPE 0f28, 22a8 and 119a), which is never
  run as an HD Audio controller ([`src/discover/`](../src/discover), [`src/controller/sst.rs`](../src/controller/sst.rs)).
- `MkDeviceClaim` gives this process exclusive controller ownership,
  `MkPciConfigWrite` turns on memory decoding at the claim and bus mastering
  once the controller is reset, and `MkPciConfigRead` reads the command word
  and Intel TCSEL, DEVC and CGCTL for the boot log.
- `MkMmioMap` maps the BAR0 register window.
- `MkIrqBind` binds one MSI-X vector, else MSI, else the legacy line when
  firmware routed one, else the driver runs polled ([`src/setup/irq.rs`](../src/setup/irq.rs),
  [`src/setup/irq_plan.rs`](../src/setup/irq_plan.rs)). `MkIrqWait` and `MkIrqAck` serve it.
- `MkDmaMap` takes four grants: the CORB (1 KiB), the RIRB (2 KiB), the BDL
  (one page) and the 32 KiB PCM ring ([`src/setup/dma.rs`](../src/setup/dma.rs)).
- `MkIpcRecv` and `MkIpcSend` serve `driver.hda0` on
  `service:4218:driver.hda0`.

Only `audio.server` may send to `driver.hda0`: the kernel holds the endpoint
to it (`src/services/registry/held.rs`), by name and by pid. Applications talk
to the audio server, not to this driver.

The kernel keeps scheduling, isolation, capability checks, and grant teardown.
It does not mix audio, route streams, parse codec widgets, or hold user audio.

## Interface contract

| Operation | Meaning | Reply payload |
|---|---|---|
| `OP_HEALTHCHECK` | server liveness | status word |
| `OP_CONTROLLER_INFO` | GCAP/GCTL/STATESTS snapshot | 28-byte controller record |
| `OP_CODEC_MASK` | detected codec slots | 8-byte mask payload |
| `OP_STREAM_LAYOUT` | GCAP-derived stream descriptor offsets | count plus 8-byte entries |
| `OP_CODEC_LIST` | codec vendor ids, asked over the CORB | count plus 8-byte entries |
| `OP_PLAY_TONE` | refill the PCM ring with the test tone and restart the stream | status word |
| `OP_WRITE_PCM` | queue up to 4096 bytes of PCM | status word, `E_AGAIN` (-11) when the queue is full |
| `OP_STREAM_START` | silence the ring and start the stream fed from the queue | status word |
| `OP_STREAM_STOP` | clear the RUN bit of the stream and drop the queue | status word |
| `OP_OUTPUT_STATUS` | whether this machine plays, and if not, why | 12-byte output status |

On a machine it cannot play on the driver holds no hardware and answers only
`OP_HEALTHCHECK` and `OP_OUTPUT_STATUS`; every other op is `E_NODEV` (-19).

Only `OP_WRITE_PCM` takes a body; any other op with a body, or a header the
driver refuses, is answered `E_INVAL`.

## Authority

The manifest grants `IPC`, `Memory`, `DeviceEnum`, `Driver`, `Mmio`, `Irq`
and `Dma` (`CAPSULE_REQUIRED_CAPS = 0xF8018`). `Debug` (`0x100`) is optional:
only a `capsule-serial-debug` build grants it, and without it the `[HDA]`
marks are dropped.

```text
allowed:   HDA controller claim, BAR0 registers, IRQ, verb ring and stream DMA, IPC
forbidden: filesystem, mixer policy, microphone policy, admin
```

## Privacy and persistence

The driver plays what the audio server sends and records nothing. No input
stream is opened, so no microphone samples are read. PCM lives in the 64 KiB
queue in the heap of the capsule and in the PCM ring, a DMA grant the broker zeroes
before it frees it. No samples or stream state are persisted, and no runtime
state survives process exit.
