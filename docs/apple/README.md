# Apple silicon

NØNOS on Apple silicon Macs, with the MacBook Air M5 as the reference
machine. The pages here are for the person installing NØNOS on that
machine and for anyone changing the first stage or the installer. The
program of work, row by row, is [the roadmap](../roadmap/apple.md).

| Page | What it covers |
|---|---|
| [install.md](install.md) | Installing NØNOS on the M5: which build, what to have ready, the steps in order, and going back |
| [m5-runs.md](m5-runs.md) | What only the M5 itself can show, in order, and what is filed from each run |
| [support.md](support.md) | What NØNOS supports on the M5, part by part, and what each still needs |
| [installer/](installer/README.md) | `nonos-install-mac`: overview, design, interfaces, operations |
| [install-a1-dev.md](install-a1-dev.md) | Installing the first stage with the development build of the installer, step by step, and removing it |
| [install-partition.md](install-partition.md) | Installing with the partition build: the boot area and data area beside macOS, and removing them |
| [release-signing.md](release-signing.md) | Building and signing a release `boot.bin` and installer: what runs on the build machine, what the release signer signs |
| [a1-stage1-on-the-panel.md](a1-stage1-on-the-panel.md) | Row A1: what the first stage must show on the panel, and how the run is filed |
| [macos-intact.md](macos-intact.md) | Row A-16: macOS boot policy before the install, and what must read the same after |
| [rollback.md](rollback.md) | Rollback protection without a TPM: the stage compiled floor and the recorded floor of the boot area |
| [coprocessors.md](coprocessors.md) | Talking to the coprocessors: the ASC mailbox, RTKit messages and its boot handshake |
| [firmware.md](firmware.md) | Firmware read from the macOS of the user at install, its manifest, and the check at boot |
| [input.md](input.md) | The keyboard and trackpad: the DockChannel MTP speaks HID over |
| [dart.md](dart.md) | The DART t8110: geometry, page tables, the unit, and how an unmapped page comes back |
| [m5-map.md](m5-map.md) | the device tree of the M5, node by node, against the rows of the roadmap |
| [sme.md](sme.md) | SME for tasks: the state each owns, lazy opening, the switch order, TPIDR2_EL0, signals, exec and power-down, and how each is held |
| [m5-decode.md](m5-decode.md) | Tide prompt and decode rates on the M5 under macOS, SME class included, beside llama.cpp CPU and Metal builds |
