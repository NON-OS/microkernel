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

## Parts

- [Desktop, Linux and NØNOS applications](os-applications.md)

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
rated speed of the device on real hardware. The HP laptop still needs ACPI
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
clients against Arti, C Tor and the Nym client itself.

## Installer and self-update

Exists: `installer`, `nonos_install`, `install`, A/B boot slots.

Missing: install beside or instead of Windows on the HP and beside macOS
on the M5. Self-update end to end: the image built reproducibly, a second
machine rebuilding it to the same digest, the signature checked, the image
fetched over Tor or Nym, receipt and rollback floor checked, installed to
the spare slot, and rolled back automatically when the new slot fails its
boot test.

Done when: the self-update row runs end to end on two machines.
