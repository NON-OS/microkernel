# capsule_driver_ac97

## Role

`capsule_driver_ac97` drives the Intel 82801AA (ICH) AC'97 audio controller
(PCI 8086:2415) and the codec on its link: QEMU `AC97` and VirtualBox
AC'97. It plays what the audio server mixes, at 48 kHz, 16-bit stereo. The
audio server reaches it exactly as it reaches the HD Audio driver.

```text
audio.server --NHDA (write PCM, start, stop, output status)--> driver.ac97_0
                                                                   |
                         queue -> four 8 KiB periods in DMA <- refill on the
                         the position of the engine; 32 descriptors loop over them
```

## Parts

- [Contracts, authority, privacy and the runtime lifecycle](docs/contract.md)
- [Release target, evidence, checklists and verification](docs/release.md)
