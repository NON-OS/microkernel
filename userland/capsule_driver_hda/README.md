# capsule_driver_hda

## Role

`capsule_driver_hda` is the Intel HD Audio controller capsule. It owns the PCI
HDA controller in userland: the register BAR, the CORB/RIRB verb rings, one
output stream with its buffer descriptor list, and the PCM ring the stream
plays from. It serves `driver.hda0` to the audio server.

```text
audio.server (the only sender the kernel admits)
    |
    | NHDA requests: info, tone, PCM chunks, stream start and stop
    v
driver.hda0 -- BAR0 MMIO, CORB/RIRB + BDL + PCM DMA --> HDA controller
    |
    `-- one MSI-X vector, else MSI, else INTx, else polled
```

## Parts

- [The microkernel and interface contracts, authority, privacy and persistence](docs/contracts.md)
- [The runtime lifecycle](docs/lifecycle.md)
- [The failure model and the implemented surface](docs/failures.md)
- [The wire format, state, operating rules, planned capture and hardware volume, release and verification](docs/release.md)

## Explicit non-goals today

No capture stream, mixer, volume policy beyond the 0 dB step of each amp, HDMI
or DisplayPort output, Intel SOF or AMD ACP DSP audio, per-board Realtek
fixups beyond the HP GPIO case, more than one output stream, or persistent
audio state is implemented here. The PCI configuration writes Linux makes on
Intel (TCSEL, DEVC no-snoop, CGCTL clock gating around the reset) and AMD
(snoop at 0x42) need the PCI write allowlist of the broker widened; until then
the driver reads and logs them and flushes its DMA buffers from the cache.
