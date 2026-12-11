# The operating system

NØNOS is a whole operating system before it is a machine for running
models. This page lists each part a person uses every day: what exists in
the tree, what it still lacks for 0.9.4, and the test that decides it is
done. The release rows named here are defined in
[`docs/release/0.9.4-gates.md`](../release/0.9.4-gates.md).

Requirements common to every application:

- it draws with the toolkit design system and none of its own chrome;
- everything is reachable from the keyboard;
- text is sharp at 1080p, 4K and the panel of the MacBook Air M5;
- it survives a 24-hour soak under fuzzed input without a crash;
- every parser it owns is fuzzed;
- every grant it needs is asked for in words the person can read.

## Kernel, boot and trust

Exists: a capability microkernel in Rust (x86_64; aarch64 as a preview
target behind `nonos-arch-preview`), a UEFI loader, a kernel signed with
both Ed25519 and ML-DSA-65, a STARK checked for every capsule before it
runs, admissions measured into PCR 14, live attestation, SMP, and the
first stage of the Apple silicon loader (`nonos-apple-stage1`).

Missing: the attest selftest lane; the reduction of the trusted core that
the proofs target; aarch64 as a release target.

Done when: rows S1 to S4 pass, every selftest lane runs the boot check, and
the formal scoreboard is regenerated at the release commit
([formal.md](formal.md)).

## Drivers

Exists: 67 driver capsules.

| Class | Devices |
|---|---|
| Storage | NVMe, AHCI, UFS, SDHCI, USB mass storage, virtio-blk |
| USB | xHCI, EHCI, OHCI, UHCI, hubs, HID, audio, UVC video |
| Wi-Fi | Intel iwlwifi, MediaTek mt7921, Realtek 8821ce, 8822ce, 8852be |
| Ethernet | Intel e1000, e1000e, igb, igc, ixgbe; Realtek; USB adapters |
| Input | PS/2, I2C-HID and SPI-HID touchpads |
| Other | HD Audio, Intel display, smart cards and FIDO keys, virtio set |

Missing: most drivers have run only under QEMU. Each must run at the
the rated speed of the device on real hardware. The HP laptop still needs ACPI
battery, lid and suspend, and its exact Wi-Fi and touchpad confirmed. The
M5 needs its own set ([apple.md](apple.md)). GPU drivers follow the
release.

Done when: the hardware rows pass on the HP and the M5, each driver is
fuzzed at its device boundary, and every DMA goes through the IOMMU.

## File systems and storage

Exists: `blockfs`, `blockfs_volume`, `cryptoblock` (the encrypted
volume), `vfs` (the desktop file store), `ramfs`, and `user_files`
(Documents, Downloads, Music, Pictures and Videos on the encrypted volume).

Missing: an on-disk file system that is journaled or copy-on-write, with
snapshots, under the continuous history of Vault ([vault.md](vault.md));
power-cut safety shown by test; read and write of FAT, exFAT and ext4
drives the person plugs in; per-application quotas.

Done when: 10,000 power cuts under load leave no corruption, a Vault
restore matches byte for byte, and external drives are read and written.

## Network

Exists: the whole stack as capsules (L2, IP, TCP, UDP, DHCP, DNS, NTP,
sockets), the Tor client (ntor handshake, onion circuits), the Nym mixnet
client (`capsule_net_nym`, `capsule_net_anon`, `anon_link`), SOCKS5 and
TLS.

Missing: Wi-Fi on the HP; every application reaching the internet only
through Tor or Nym, with a per-application choice; the privacy rows
measured ([privacy.md](privacy.md)).

Done when: the privacy rows PV1 to PV3 pass, and throughput and latency
are published against Linux on the same machine, and the Tor and Nym
clients against Arti, C Tor and the client of Nym.

## Desktop applications

| Application | Code | Done when |
|---|---|---|
| Desktop, window manager | `desktop_shell`, `wm`, `compositor`, `toolkit` | [city.md](city.md); 60 fps; every application inside the design system |
| Terminal (`nsh`) | nine tabs, VT emulator, line editor | vttest, Unicode, true colour, 10,000 lines per second scrolled, ssh with attestation (`nsh_attest`), measured against the fastest terminals |
| Browser | own engine: HTML, CSS, layout, paint, TLS 1.3 | the most visited sites render usably; WPT subsets measured against Firefox and Chromium; JavaScript (QuickJS) boxed; every fetch over Tor or Nym; no fingerprinting fields; parsers fuzzed |
| Files | `file_manager` over `vfs` and `user_files` | copy, move, search, preview, trash, external drives, grants shown |
| Settings, login, setup | `settings`, `login`, `setup_wizard` | every setting reachable; first boot to a working desktop in under two minutes |
| Text editor | `text_editor` | syntax highlighting, large files, language servers from the native toolchains |
| Wallet | `wallet_nonos` (ETH, NOX, USDC, staking); key only in the keyring | signs only what the person has read |
| Chat | `simplex_ui` (SimpleX) | messages over Nym, no account |
| Media | `image_viewer`, `video_player`, `audio_player`, `image_codec` | common formats; decoders fuzzed |
| Tools | calculator, clock, mdview, csview, qrgen, process manager | the process manager shares the view of the City of running work |
| Proof panel | `attest`, `prove` | row P1 |

Each is compared with what macOS, Windows and GNOME ship for the same job,
and the comparison is published.

## Linux applications

Exists: `capsule_linux`, the Linux personality. Unmodified x86_64 Linux
binaries run in processes that hold no NØNOS capability. 230 of 373 system
calls are served. Alpine, Debian and pacman packages install.

Missing: every call the stock toolchains and common applications make;
the selftest linux lane; arm64 Linux binaries for the M5; graphical Linux
applications (Wayland) in a window of the desktop; file grants asked in
words.

Done when: the 200 most installed packages run their own test suites,
the linux lane passes, and the refused escape shows of a Linux program on the
desktop.

## NØNOS applications and the Agora

Exists: `nonos dev new`, `grant` and `confirm` (row A4.1-3); the store
window with NØNOS, Linux and Community tabs and six install gates per
listing; `market`, `market_proto`, `marketplace_abi` and the payment
capsules.

How publishing works: a developer writes an application,
`nonos dev build` compiles it on the machine and signs it with the
the root key of the developer, the local prover makes its proof, and
`nonos dev publish` lists it in the Agora with its capabilities in words,
its receipt chain and its price. Another machine installs it only through
the six gates, and it runs with only what the person grants.

Missing: native compilers ([runtimes.md](runtimes.md)); build on the
machine; developer root, local prover, install, open and publish to a
second machine; community review and reports; paid install; the SDK and
its documentation.

Done when: an application built on one machine is published, installed
on a second through all six gates, paid for on a local mainnet fork, and
its receipt checked.

## Installer and self-update

Exists: `installer`, `nonos_install`, `install`, A/B boot slots.

Missing: install beside or instead of Windows on the HP and beside macOS
on the M5. Self-update end to end: the image built reproducibly, a second
machine rebuilding it to the same digest, the signature checked, the image
fetched over Tor or Nym, receipt and rollback floor checked, installed to
the spare slot, and rolled back automatically when the new slot fails its
boot test.

Done when: the self-update row runs end to end on two machines.
