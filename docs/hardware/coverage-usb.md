# Coverage: USB

Written by `tools/hardware/coverage.py` from `coverage-parts.tsv`; edit that file,
not this page. [How to read it](coverage.md#how-to-read-it).

| Priority | Part | Years | How common | Ids | Named by the driver | In Standard | Gap |
|---|---|---|---|---|---|---|---|
| P1 | xHCI, any vendor (Intel PCH, AMD, ASMedia, Renesas, Fresco) | 2017-2026 | most machines | `class:0c/03/30` | by class | yes | class match; no per-vendor quirk table (only Thunderbolt ordering) |
| P1 | USB hubs (internal laptop hubs, front-panel hubs, docks, keyboards) | 2017-2026 | most machines | `usb:09` | by class | yes | in Standard since 25 October; never booted behind a real hub |
| P2 | USB microphones and headsets (audio class capture) | 2017-2026 | most machines | `usb:01/02` | by class | no | driver exists, in no image on 2026-12-20: `microkernel-full-gui` does not list it ([`Cargo.toml:1274`](../../Cargo.toml#L1274 "microkernel-full-gui")) |
| P2 | USB Attached SCSI sticks and SSDs | 2017-2026 | common | `usb:08/06/62` | by class | no feature | UAS crate exists; usb_msc is BOT only, which most UAS devices also offer |
| P2 | USB Ethernet (CDC ECM/NCM, RNDIS) and USB audio class | 2017-2026 | common | `usb:02/06` `usb:02/0d` `usb:01/01` | by class | yes | USB audio: booted in QEMU (usb-audio on xHCI): bound, the audio server moved to it, and back to HDA once it was unplugged; CDC ECM/NCM and RNDIS: in the default image ([`Cargo.toml:1286-1288`](../../Cargo.toml#L1286-L1288 "nonos-capsule-driver-cdc-ecm")) and held to xHCI ([`src/services/registry/held_lists.rs:65-67`](../../src/services/registry/held_lists.rs#L65-L67 "driver.cdc_ecm0")); never booted with an adapter |
