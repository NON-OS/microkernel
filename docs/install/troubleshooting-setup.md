# Troubleshooting: setup, the installer and after installing

The messages of setup and Wi-Fi joins, of the installer, and of the first
boots from an installed disk, what each one means, and what to do about it.

## Setup and Wi-Fi

| Message | Meaning and what to do |
|---|---|
| `No Wi-Fi driver is running: none for this chip yet, or it did not start.` | no driver answers for this card; Settings names the chip. The screen also suggests a USB Wi-Fi adapter, but NONOS has no USB Wi-Fi driver: every Wi-Fi driver is for a PCI card ([Audio; Wi-Fi](../hardware/matrix-audio-wifi.md)). A wired card that got no address in 0.9.2 gets one on QEMU since 0.9.3, and has not been booted on real hardware ([the receive fault](../drivers/ethernet/README.md#the-receive-fault)) |
| `card not supported yet; use Ethernet or USB Wi-Fi` | the iwlwifi driver took the card but has no air path for it. A wired card does not help on real hardware in this release, for the reason in the row above |
| `firmware stopped:` and a step | the RTL8821CE firmware load stopped at that step; report it with the log |
| `This boot runs no network: the boot menu chose it.` | Safe Mode or Air-Gapped; boot Standard for a network |
| `[SETUP] not started:` and a reason | setup could not draw; the desktop starts without it |
| `Not applied to this session:` and names | the settings service refused those answers; set them again in Settings |
| `Nothing was applied to this session: there is no settings service` | no answer took effect this boot |

A Wi-Fi join ends with one of these lines:

| Line | What to do |
|---|---|
| `The network was not heard on any channel` | move closer and scan again: `s` in setup, Enter on the Settings Wi-Fi page |
| `The access point refused the association` | the access point said no; try again |
| `The handshake did not finish; check the passphrase` | a wrong passphrase ends here; type it again |
| `A passphrase is 8 to 63 characters, or 64 hex digits` | the passphrase has the wrong length |
| `The network security is not supported (open, TKIP or Enterprise)` | NONOS cannot join this network |
| `WPA3: the access point did not accept the password` | type the password again |
| `This driver cannot join networks yet` | the iwlwifi driver cannot join on this card |
| `The driver did not answer` | the driver stopped answering; collect the log |

Remembering a network can fail with `No NONOS store on this boot disk`, `This boot keeps nothing across reboots` (Amnesic chosen), `No TPM to seal the passphrase with`, or, after a firmware or kernel change, `Sealed before a kernel, firmware or Secure Boot change`.

## The installer

| Where | Message | What to do |
|---|---|---|
| Welcome | `the bootloader did not record the running image` | boot from a stick written from a sealed image |
| Welcome | `the bootloader handed over no trailer or boot-root record, and a disk without them would not boot` | the same |
| Disks | `No driver is serving a disk yet, so there is nowhere to install for now.` | wait for the next look, press `r`, and check the disk is enabled in the firmware |
| Disks | `Intel RST/VMD is on: set the BIOS storage mode to AHCI (or turn VMD off), then boot this stick again.` | change the storage mode in the firmware |
| Disks | `holds the loader this boot ran, so it may be the boot disk: not offered` | the disk carries this same build and the firmware gave no record of the boot partition |
| Confirm | `NONOS needs a disk of at least` | use a disk of 2177 MiB or more |
| Confirm | `this disk uses 4096-byte blocks` | use a disk with 512-byte blocks |
| Confirm | `this boot store is still loading; choose the disk again` | press Escape, wait, choose the disk again |
| Stopped | `the disk refused a transfer (status` and a number | the drive failed a write; the next lines name the request |
| Stopped | `sector` and a number, `read back different from what was written` | install again; if the read-back fails twice, the disk is failing |
| Stopped | `stopped by you before the table was written` | you pressed Escape; the disk has no partition table now |

When a write stops, the Stopped screen says whether the disk has a complete table and tells you not to boot it, names the request the driver refused, and says what to do next.

## After installing

| Log line or message | Meaning |
|---|---|
| `[DATA] refused with EIO: MachineKey(...)` | no TPM key, so the [data volume](../overview/glossary-claim-epoch.md#data-volume) stays closed |
| `[DATA] refused with EIO: Unopenable` | the boot state changed since the volume was made, and the kernel will not format over it ([Update](update.md)) |
| `[DATA] live boot:` and `no volume in memory` | a boot from the stick with too little free memory for the data volume in RAM |
| `[VFS] refused persist: amnesic boot` | the Mode step chose Amnesic, so nothing is kept |

The two `refused with EIO` lines print when a program, such as the model fetcher, asks for the volume. The lines of the kernel itself for the first two, `[DATA] no machine key` and `[DATA] the volume holds data this key cannot open`, go to its structured log, which nothing installs in this release, so they never print ([Logging](../kernel/logging.md#the-structured-log-and-the-debug-ring)). `[DATA] formatted a volume of` goes straight to the console and does print.

## See also

- [Troubleshooting](troubleshooting.md)
- [Where this comes from](troubleshooting-sources.md)
- [First boot](first-boot.md)
- [Install to disk](install-to-disk.md)
