# Troubleshooting: setup, the installer and after installing

The messages of setup and Wi-Fi joins, of the installer, and of the first
boots from an installed disk, what each one means, and what to do about it.

## Setup and Wi-Fi

| Message | Meaning and what to do |
|---|---|
| `Kernel setup has Network off, so no network driver started.` ([network_lines.rs](../../userland/capsule_setup_wizard/src/render/screens/network_lines.rs#L77 "Kernel")) | [kernel setup](../boot/kernel-setup.md) has the network off, as it starts on a real machine, so no network driver starts, wired or Wi-Fi: restart, highlight an entry in the boot menu, press `k`, and set Network to `Wired and Wi-Fi` |
| `Kernel setup has Network on Wired only, so no Wi-Fi driver started.` ([network_lines.rs](../../userland/capsule_setup_wizard/src/render/screens/network_lines.rs#L85 "Kernel")) | wired drivers start and Wi-Fi drivers do not: use a cable, or set Network to `Wired and Wi-Fi` in kernel setup |
| `DMA protection is off, so no network card may be claimed.` ([network_lines.rs](../../userland/capsule_setup_wizard/src/render/screens/network_lines.rs#L81 "DMA")) | with DMA protection off only one disk and one display controller may be claimed, so no network, USB, Wi-Fi or sound driver runs ([`unconfined_rule.rs`](../../src/hardware/broker/confine/unconfined_rule.rs#L17 "Which")): turn VT-d or AMD-Vi on in the firmware and restart |
| `USB keyboard: the USB ports are not read: DMA protection is off, so no USB controller may be claimed.` ([found.rs](../../userland/capsule_setup_wizard/src/keyless/found.rs#L129 "USB")) | the same: no USB keyboard or mouse works until VT-d or AMD-Vi is on; a built-in keyboard on the PS/2 controller still does |
| `No Wi-Fi driver is running: none for this chip yet, or it did not start.` ([network_lines.rs](../../userland/capsule_setup_wizard/src/render/screens/network_lines.rs#L89 "No")) | the boot chose nothing that stops a Wi-Fi driver, and none answers for this card; Settings names the chip. The screen also says `Use Ethernet or USB tethering`: there is no driver for a USB Wi-Fi adapter, every Wi-Fi driver is for a PCI card ([Audio; Wi-Fi](../hardware/matrix-audio-wifi.md)). A wired card that got no address in 0.9.2 gets one on QEMU since 0.9.3, and has not been booted on real hardware ([the receive fault](../drivers/ethernet/README.md#the-receive-fault)) |
| `This card is not supported; use Ethernet or USB tethering` ([stage_kind.rs](../../userland/nonos_wifi_client/src/driver/stage_kind.rs#L70 "NoAirPath")) | the iwlwifi driver took the card but has no air path for it. A wired card does not help on real hardware in this release, for the reason in the row above |
| `firmware stopped:` and a step ([stop.rs](../../userland/nonos_wifi_client/src/driver/stop.rs#L49 "put")) | the RTL8821CE firmware load stopped at that step; report it with the log |
| `This boot runs no network: the boot menu chose it.` ([network_lines.rs](../../userland/capsule_setup_wizard/src/render/screens/network_lines.rs#L75 "This")) | Safe Mode or Air-Gapped; boot Standard for a network |
| `The disk this computer started from has not loaded. From a USB stick? Check it is in.` ([late.rs](../../userland/capsule_setup_wizard/src/render/screens/late.rs#L30 "SAID")) | the store of the disk this boot came from had not loaded a minute after setup started, as when the driver of a USB stick never finds it: check that the stick is in and stays in. Setup asks its questions meanwhile; answers an earlier start kept are used if the disk loads while screen 1 is shown, and the answers given are kept only once it has loaded |
| `[SETUP] not started:` and a reason ([main.rs](../../userland/capsule_setup_wizard/src/main.rs#L44 "not started")) | setup could not draw; the desktop starts without it |
| `Not applied to this session:` and names ([unsaved.rs](../../userland/capsule_setup_wizard/src/render/screens/unsaved.rs#L51 "HEAD")) | the settings service refused those answers; set them again in Settings |
| `Nothing was applied to this session: there is no settings service` ([unsaved.rs](../../userland/capsule_setup_wizard/src/render/screens/unsaved.rs#L53 "NONE_TAKEN")) | no answer took effect this boot |

A Wi-Fi join ends with one of these lines:

| Line | What to do |
|---|---|
| `The network was not heard on any channel` ([join_text.rs](../../userland/nonos_wifi_client/src/driver/join_text.rs#L22 "heard")) | move closer and scan again: `s` in setup, unless a secured network not yet joined is highlighted, Enter on the Settings Wi-Fi page |
| `The access point refused to let this computer join` ([join_text.rs](../../userland/nonos_wifi_client/src/driver/join_text.rs#L24 "refused")) | the access point said no; try again |
| `The handshake did not finish; check the passphrase` ([join_text.rs](../../userland/nonos_wifi_client/src/driver/join_text.rs#L29 "handshake")) | a wrong passphrase ends here; type it again |
| `A passphrase is 8 to 63 characters, or 64 hex digits` ([join_text.rs](../../userland/nonos_wifi_client/src/driver/join_text.rs#L32 "passphrase")) | the passphrase has the wrong length |
| `Open, TKIP and Enterprise networks are refused` ([join_text.rs](../../userland/nonos_wifi_client/src/driver/join_text.rs#L31 "Enterprise")) | NONOS cannot join this network |
| `WPA3: the access point did not accept the passphrase` ([join_text.rs](../../userland/nonos_wifi_client/src/driver/join_text.rs#L33 "WPA3")) | type the passphrase again |
| `This driver cannot join networks yet` ([join_text.rs](../../userland/nonos_wifi_client/src/driver/join_text.rs#L39 "CANNOT_JOIN")) | the iwlwifi driver cannot join on this card |
| `The driver did not answer` ([join_text.rs](../../userland/nonos_wifi_client/src/driver/join_text.rs#L40 "NO_REPLY")) | the driver stopped answering; collect the log |

Remembering a network can fail with `No NØNOS store on this boot disk`, `Nothing is kept past this boot` (Amnesic chosen), `No TPM to seal the passphrase with`, or, after a firmware or kernel change, `Sealed before a kernel, firmware or Secure Boot change` ([error.rs](../../userland/nonos_wifi_client/src/saved/error.rs#L42 "NoStore")).

## The installer

| Where | Message | What to do |
|---|---|---|
| Welcome | `the bootloader did not record the running image` ([load.rs](../../userland/capsule_install/src/install/source/load.rs#L56 "bootloader")) | boot from a stick written from a sealed image |
| Welcome | `the bootloader handed over no trailer or boot-root record, and a disk without them would not boot` ([load.rs](../../userland/capsule_install/src/install/source/load.rs#L64 "bootloader")) | the same |
| Disks | `No driver is serving a disk yet, so there is nowhere to install for now.` ([disks.rs](../../userland/capsule_install/src/install/ui/screens/disks.rs#L38 "NO_DISK")) | wait for the next look, press `r`, and check the disk is enabled in the firmware |
| Disks | `Intel RST/VMD is on: set the BIOS storage mode to AHCI (or turn VMD off), then start from this stick again.` ([disks.rs](../../userland/capsule_install/src/install/ui/screens/disks.rs#L40 "RAID")) | change the storage mode in the firmware |
| Disks | `holds the loader this boot ran, so it may be the boot disk: not offered` ([`userland/nonos_blk_client/src/disks/chosen.rs:52`](../../userland/nonos_blk_client/src/disks/chosen.rs#L52 "holds")) | the disk carries this same build and the firmware gave no record of the boot partition |
| Confirm | `NØNOS needs a disk of at least` ([error_text.rs](../../userland/nonos_disk/src/writer/error_text.rs#L30 "DiskTooSmall")) | use a disk of 2177 MiB or more |
| Confirm | `This disk uses 4096-byte blocks` ([describe.rs](../../userland/nonos_blk_client/src/disks/describe.rs#L54 "this")) | use a disk with 512-byte blocks |
| Confirm | `this boot's store is still loading; choose the disk again` ([`userland/capsule_install/src/install/job/plan.rs:48`](../../userland/capsule_install/src/install/job/plan.rs#L48 "from")) | press Escape, wait, choose the disk again |
| Stopped | `the disk refused a transfer (status` and a number ([error_text.rs](../../userland/nonos_disk/src/writer/error_text.rs#L41 "Sink")) | the drive failed a write; the next lines name the request |
| Stopped | `sector` and a number, `read back different from what was written` ([error_text.rs](../../userland/nonos_disk/src/writer/error_text.rs#L43 "write")) | install again; if the read-back fails twice, the disk is failing |
| Stopped | `stopped by you before the table was written` ([`userland/capsule_install/src/install/event/cancel.rs:55`](../../userland/capsule_install/src/install/event/cancel.rs#L55 "stopped")) | you pressed Escape; the disk has no partition table now |
| Stopped | `stopped by you before the update was complete` | you pressed Escape; update the disk again to finish, your data is as it was |

When a write stops, the Stopped screen names the disk, says whether it has a complete table and whether to boot it, or that nothing was written to it, names the request the driver refused, and says what to do next.

## After installing

| Log line or message | Meaning |
|---|---|
| `[DATA] refused with EIO: MachineKey(...)` ([`src/syscall/microkernel/data/errno.rs:57`](../../src/syscall/microkernel/data/errno.rs#L57 "line")) | no TPM key, so the [data volume](../overview/glossary-claim-epoch.md#data-volume) stays closed |
| `[DATA] refused with EIO: Unopenable` | the boot state changed since the volume was made, and the kernel will not format over it ([Update](update.md)) |
| `[DATA] live boot:` and `no volume in memory` ([`src/fs/blockfs_volume/session.rs:62`](../../src/fs/blockfs_volume/session.rs#L62 "live")) | a boot from the stick with too little free memory for the data volume in RAM |
| `[VFS] refused persist: amnesic boot (pid N)` ([persist_said.rs](../../userland/capsule_vfs/src/server/handlers/persist_said.rs#L58 "amnesic")) | the Mode step chose Amnesic, so nothing is kept; the program with that pid asked to keep a file, and its next refusals are counted, the count said at the 100th and each power of ten on |

The two `refused with EIO` lines print when a program, such as the model fetcher, asks for the volume. The lines of the kernel itself for the first two, `[DATA] no machine key` ([key_pick.rs](../../src/fs/blockfs_volume/key_pick.rs#L39 "warn")) and `[DATA] the volume holds data this key cannot open`, go to its structured log, which nothing installs in this release, so they never print ([Logging](../kernel/logging.md#the-structured-log-and-the-debug-ring)). `[DATA] formatted a volume of` goes straight to the console and does print ([mount_or_format.rs](../../src/fs/blockfs_volume/mount_or_format.rs#L69 "say")).

## See also

- [Troubleshooting](troubleshooting.md)
- [Where this comes from](troubleshooting-sources.md)
- [First boot](first-boot.md)
- [Install to disk](install-to-disk.md)
