# Troubleshooting

The messages NONOS shows when a boot, setup or an install stops, what each one means, and what to do about it.

## Where it stopped

Find the last thing the machine showed, then read its section.

| Last thing you saw | Read |
|---|---|
| no NONOS screen at all | [The firmware does not start the stick](#the-firmware-does-not-start-the-stick) |
| `Refused here, missing:` under a boot menu entry | [The boot menu says Refused here](#the-boot-menu-says-refused-here) |
| the Ø in amber and a title beside it, or `boot refused` | [The loader stops](#the-loader-stops) |
| a notice band, such as `NONOS BOOT STOPPED` | [The kernel stops](#the-kernel-stops) |
| the boot menu or the checks of the loader, then a screen that never changes | [The kernel stops](#the-kernel-stops) |
| a `[PROFILE]` line, or an app that does not open | [Programs that do not start](#programs-that-do-not-start) |
| a message in setup, or a Wi-Fi join that fails | [Setup and Wi-Fi](troubleshooting-setup.md#setup-and-wi-fi) |
| a message in the installer | [The installer](troubleshooting-setup.md#the-installer) |
| a `[DATA]` or `[VFS]` line after installing | [After installing](troubleshooting-setup.md#after-installing) |

## Collect what NONOS says

Before you change anything, keep what the machine told you:

- The screen. A refusal from the loader stays up for 30 seconds or until you press a key, then the machine restarts ([`nonos-bootloader/src/display/boot/refusal/hold.rs:24`](../../nonos-bootloader/src/display/boot/refusal/hold.rs#L24 "HOLD_S")). Write down its title and the reason, the last line of the words, in amber.
- The kernel log, from the Terminal, once the desktop is up. `log` shows the newest 200 lines ([`userland/capsule_terminal/src/command/builtin/log_lines.rs:27`](../../userland/capsule_terminal/src/command/builtin/log_lines.rs#L27 "NEWEST")), `log` with words shows only the lines that name one of them, and `log >` with a file name keeps them. The kernel keeps the first 64 KiB of the boot and the last 64 KiB after it.
- The [serial console](../overview/glossary-rollback-index.md#serial-console), if the machine has a serial port. Under QEMU it is the terminal `make boot` runs in, and with `--headless` the boot tool writes it to `target/qemu/serial.log` ([`tools/nonos_qemu/options.py:80`](../../tools/nonos_qemu/options.py#L80 "add_argument")).

```
log
log rtl wifi
log > boot-log.txt
```

Not tested in this release.

The kernel keeps that log on `standard`, `qemu` and development images. On a `standard` image it holds the lines of the kernel itself only, since no capsule writes to the console there. A `hardened` or `airgapped` image keeps no copy of the console, so `log` shows at most the lines of the hardware census, which the kernel keeps whole apart from the console, and prints `log: no line matches` when there is nothing ([`userland/capsule_terminal/src/command/builtin/log.rs:48-53`](../../userland/capsule_terminal/src/command/builtin/log.rs#L48-L53 "no line matches")). If `log` prints `log: the kernel would not hand over its log (this terminal needs AttestRead)`, this Terminal was not granted the log.

To report a machine, follow [Reporting a machine](../hardware/report.md).

## The firmware does not start the stick

If no NONOS screen appears at all, either the firmware did not start the loader, or it gave the loader no graphics display, which the boot menu and the refusal screens need.

- Set the firmware to boot in UEFI mode. The stick has no legacy BIOS path ([Requirements](requirements.md#processor-and-firmware)).
- With [Secure Boot](../overview/glossary-rollback-index.md#secure-boot) on, the firmware starts the loader only if it trusts the NONOS db certificate, because the seal signs the loader with that key alone. Turn Secure Boot off and boot Standard ([Requirements](requirements.md#secure-boot-and-the-tpm)). Not tested in this release.
- Write the stick again and compare it with the image ([Check the write](usb-stick.md#check-the-write)).

## The boot menu says Refused here

Under the selected entry the menu says when this machine does not meet what that entry needs. After `Refused here, missing:` it names what that is ([`nonos-bootloader/src/bootmenu/ready.rs:51`](../../nonos-bootloader/src/bootmenu/ready.rs#L51 "needs")):

| Name | What to do |
|---|---|
| `crypto self-test` | the BLAKE3 or Ed25519 of the loader itself gave a wrong answer; write the stick again |
| `signing keys` | this loader carries no key to check the kernel with; use a sealed image |
| `hardware RNG` | turn on RDRAND or the TPM in the firmware; a virtual machine needs virtio-rng |
| `Secure Boot`, `PK`, `db` | Hardened, or any entry on a `hardened` or `airgapped` image: turn Secure Boot on, with its keys enrolled, or pick Standard on a `standard` image |
| `TPM 2.0` | Hardened, or any entry on a `hardened` or `airgapped` image: turn the TPM on in the firmware, or pick Standard on a `standard` image |

Air-Gapped also needs a TPM, though the menu does not list it there ([Boot modes](boot-modes.md)).

## The loader stops

A loader refusal shows a title, what happened, what to do, and the reason of the loader in amber. Beside it stand the checks, the one that refused in amber too. The title comes from the start of the reason. The titles this release shows ([kernel.rs](../../nonos-bootloader/src/display/boot/refusal/kernel.rs#L24 "title"), [`nonos-bootloader/src/display/boot/refusal/platform.rs:28`](../../nonos-bootloader/src/display/boot/refusal/platform.rs#L28 "PLATFORM")):

| Title | Meaning | What to do |
|---|---|---|
| No kernel on this disk | no `EFI/nonos/kernel.bin` on the EFI partition | boot the stick you made, or write it again |
| The kernel is not signed | the kernel carries no release signature | boot a sealed image |
| The kernel signature does not match | Ed25519 and ML-DSA-65 did not both verify | write the stick again from one release: loader and kernel must match |
| The kernel STARK attestation failed | the proof did not verify against the root this loader enrolled | use the loader and kernel of one release together |
| The kernel has no STARK attestation | the kernel carries a trailer without a STARK proof, as a development build makes it, or of another kind | the same |
| The kernel could not be read | its program headers did not load | the media may be damaged; write it again |
| This kernel is older than allowed | its [rollback index](../overview/glossary-rollback-index.md#rollback-index) is below this machine [TPM floor](../overview/glossary-peer-list.md#rollback-floor); the reason reads `Rollback: floor` and the floor, then `above image index` and the index of the image | boot a release at least as new as the last one used here ([Update](update.md)) |
| This machine lacks what the entry requires | the policy check of the entry failed; the reason reads `Security policy enforcement failed`, and the `Refused here` line of the menu names what is missing | pick an entry the menu shows as ready, or turn on Secure Boot, the TPM and RDRAND |
| Not enough randomness | the hardware gave too little randomness for the keys of the boot | turn on RDRAND or the TPM |
| Boot stopped | any other reason; the reason itself says what stopped | keep the reason and report it |

The reasons, as the screen gives them:

- `This CPU has no NX bit` or `This CPU addresses under 36 bits of physical memory`, under `Boot stopped`. The processor lacks a feature NONOS needs. If the firmware can turn NX off, check that it is on.
- `No TPM 2.0`, on Hardened and Air-Gapped. Turn the TPM on, or pick another entry.
- `No rollback floor in the TPM`, on the same entries. The release does not cover the way this machine boots. Start Standard once: a release that approves the machine then starts the floor.
- `The TPM does not answer`. Power off fully, wait a minute and try again, then turn the TPM off and on in the firmware settings or update the firmware. Recovery starts without it.
- `The place of the rollback record is taken`, `The rollback record cannot be read` and `The rollback record was deleted`. The TPM is there, and the place of the record of the oldest allowed release is used by another system or a loader with another release key, does not read, or was deleted. Power off fully and try again. The repair is to clear the TPM in the firmware settings. A clear ends every key in the TPM, so first have ready the passphrase or the recovery words, and the recovery key of any other system on the machine, such as BitLocker. Recovery starts without the record in the first two cases.
- `This loader has no release key`, on Hardened and Air-Gapped. The loader was built without the key that guards the record. Use a release whose loader has it, or pick another entry.
- `Rollback floor could not be raised to index` and a number, on Hardened and Air-Gapped ([raise.rs](../../nonos-bootloader/src/boot/crypto/rollback/raise.rs#L42 "msg")). The TPM did not take the new floor. Because the reason starts with `Rollback`, the screen title reads `This kernel is older than allowed`, though the kernel was not refused for its age. On other entries the loader only warns `Rollback floor not raised: an older kernel may still boot`.

The loader also has titles for each missing Secure Boot key, the TPM and the random source, but in this release every policy refusal reaches the screen as `Security policy enforcement failed`, so those titles are not shown.

## The kernel stops

The kernel draws a notice band when it cannot go on, and halts:

| On screen | Meaning | What to do |
|---|---|---|
| `NONOS BOOT STOPPED`, step `IOMMU` | no IOMMU is confining device DMA, or Hardened or Air-Gapped was chosen on a machine without one | hold the power button to turn the machine off, turn VT-d or AMD-Vi on in the firmware, or switch DMA protection off in the boot menu ([The IOMMU](requirements.md#the-iommu)) |
| `NONOS BOOT STOPPED`, with a step and a detail ([stop.rs](../../src/boot/stop.rs#L25 "TITLE")) | an early kernel step failed | keep the step and detail and report them |
| `The bootloader failed the kernel check` | the measurement of the loader, [boot-root record](../overview/glossary-boot-root-record.md#boot-root-record) or [STARK proof](../overview/glossary-stark-proof.md#stark-proof) did not verify | boot an image whose loader is enrolled, written from one release |
| `The bootloader could not be checked` ([loader_refusal.rs](../../src/kernel_core/init/entry/loader_refusal.rs#L45 "b")) | the boot carried no boot-root record or no loader trailer | boot a sealed image |
| `The STARK proof of this kernel was not checked` | a release kernel was started by a bootloader that did not say it checked its [STARK proof](../overview/glossary-stark-proof.md#stark-proof), such as a development or an older one | write the medium again from one release, bootloader and kernel together |
| `Install NONOS: this image has no installer` ([install_refusal.rs](../../src/kernel_core/init/entry/install_refusal.rs#L43 "b")) | the image was built without setup or the installer | restart and pick another entry; nothing was written |

Some stops draw nothing new and leave the last screen up: a CPU exception in the kernel, and a stop before the kernel can write to the framebuffer. Only a serial port shows why. Restart and try Safe Mode, which starts no network driver, no audio and no optional app; if it boots, report which entry worked. [Panic and boot stop](../kernel/panic-and-boot-stop.md) explains the kernel side.

## Programs that do not start

On Safe Mode, Air-Gapped and Recovery boots the kernel refuses network drivers and services, and on Safe Mode also the audio driver and server and the hello demo. It logs each one as `[PROFILE] Safe Mode: not started: driver.hda0` and the like. That is the mode doing its job: boot Standard to have them ([Boot modes](boot-modes.md)).

Setup and Wi-Fi joins, the installer, and the first boots after installing have [their own page](troubleshooting-setup.md).

## See also

- [Setup, the installer and after installing](troubleshooting-setup.md)
- [Where this comes from](troubleshooting-sources.md)
- [Reporting a machine](../hardware/report.md)
- [Recovery](recovery.md)
- [Boot modes](boot-modes.md)
- [Install to disk](install-to-disk.md)
- [Panic and boot stop](../kernel/panic-and-boot-stop.md)
- [Logging](../kernel/logging.md)
