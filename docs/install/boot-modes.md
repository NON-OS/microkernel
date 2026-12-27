# Boot modes

Pick an entry in the NONOS boot menu: what each of its eight entries does, and how the kernel learns which one you chose.

![The NONOS boot menu on Standard: eight entries, the checks line and READY ON THIS MACHINE](../media/shots/a01-02-boot-menu-standard_1280x800-b7d972e03056.png)

*The menu of a development image under QEMU, 2026-12-14; the image, its commit and every other entry are in [Screenshots, Section A](../media/shots/README.md).*

## The menu

1. Start the machine from the stick. The menu opens with a countdown of 10 seconds on the default entry, unless kernel setup chose another wait. On an installed machine, press any key while the Ø fills.
2. Choose an entry with Up and Down, or press its number.
3. Press Enter.

How a boot starts depends on the disk the loader is read from:

- From a USB stick, or from a disk the loader cannot name (a virtual machine disk, an SD card), the menu opens first, before anything is checked.
- From an internal NVMe or SATA disk, an installed machine, the boot starts quietly: the Ø, which fills as the checks pass, and `Any key opens the boot menu`. The checks start at once. `K` opens kernel setup there. Any other key pressed at any time before the handoff turns the line to `The boot menu opens when the checks are done`, and the menu opens once the kernel is loaded and checked, before the rollback floor is committed. An entry that runs under another mode than the default runs the policy and the checks again under that mode. Without a key, the default entry boots with no wait.
- A loader built with the `quiet-boot` feature, for release media, starts quietly from every disk, the stick included, and keeps the menu one key away.
- After a refused boot, the next boot opens the menu first wherever it starts from, so another entry can be chosen before the same refusal comes round again.

Without a graphics display of at least 800x600 the menu is lines of text, on the serial port and on the text console of the firmware, with the same keys and countdown ([The boot interface](../boot/interface.md)). With neither, the loader boots Standard.

The entries, in order ([`ENTRIES`](../../nonos-bootloader/src/bootmenu/entries.rs#L41-L70 "ENTRIES")):

| Key | Entry | What the menu says about it |
|---|---|---|
| 1 | Standard | Boots when the kernel is signed, attested and current. |
| 2 | Hardened | Standard, and refuses to boot without Secure Boot and a TPM. |
| 3 | Safe Mode | No network, no audio, no optional apps. |
| 4 | Air-Gapped | No network driver or service starts. |
| 5 | Recovery | A terminal and files. No network, no setup. |
| 6 | `Install NØNOS` | Writes to the disk you choose, after you confirm. |
| 7 | DMA protection | Off: with no IOMMU, devices may read and write all memory. Enter switches it. The sentence says what off means; the value beside the entry, `on` until switched, says which it is. |
| 8 | Shut down | Power off. |

The default entry is Standard, or the one chosen in kernel setup, and always Hardened on an image whose build floor is Hardened. The countdown runs on it, and the foot of the menu shows it, for example `Standard starts in 10 s`. Any key stops the countdown, and the line goes away.

DMA protection boots nothing. Enter switches the setting, reads it back
from the firmware, and the menu stays open (`Pick::DeviceMemory`,
[`nonos-bootloader/src/bootmenu/run.rs:107-110`](../../nonos-bootloader/src/bootmenu/run.rs#L107-L110 "DeviceMemory")).
The loader keeps it in a firmware variable that only boot services can read or
write, so no running system can grant it to itself
([`nonos-bootloader/src/boot_entry/vars.rs:18-23`](../../nonos-bootloader/src/boot_entry/vars.rs#L18-L23 "DMA")).
The line reads `on`, or `off` in amber, selected or not. It matters only on
a machine with no IOMMU in service: see
[Platform coverage](../hardware/coverage-platform.md).

### Keys

| Key | What it does |
|---|---|
| Up and Down, or `w` and `s` | move the selection, wrapping at either end |
| Home or Page Up | the first entry |
| End or Page Down | the last entry |
| `1` to `8` | jump to that entry |
| Enter | start the selected entry, or switch DMA protection |
| Tab | open or close the detail of the entry, in the text menu |
| `t`, `c` | larger text, high contrast; kept for the next boot |
| `k` | start the selected entry, with [kernel setup](../boot/kernel-setup.md) opening first once the kernel is checked; on Shut down or DMA protection, the default entry |
| `m` | the still look of the menu, without motion |
| Escape, or any other key | hold the countdown |

### What the menu tells you before you choose

Under the selected entry the menu shows one sentence. When this machine cannot start the entry, `Refused here, missing:` and the names of what is missing stand there instead. The text menu also marks every entry as ready or refused, and lists the facts of the machine under the entries: Secure Boot, the platform key, the signature database, the TPM, the rollback counter, the hardware random source, the release keys, the crypto self-test and the build floor. The names it can list are crypto self-test, signing keys, hardware RNG, Secure Boot, PK, db and TPM 2.0. The line names what the checks of the loader itself will refuse, and decides nothing itself.

## More on boot modes

| Page | What it answers |
|---|---|
| [What each entry changes](boot-modes-entries.md) | what the loader requires, what the kernel starts, how the mode reaches the kernel, development boots |
| [Where this comes from](boot-modes-sources.md) | the code behind every line of these pages, and the loader entry handlers |

## See also

- [First boot](first-boot.md)
- [Install to disk](install-to-disk.md)
- [Recovery](recovery.md)
- [Troubleshooting](troubleshooting.md)
- [Boot chain and signatures](../security/boot-chain-and-signatures.md)
- [Rollback protection](../security/rollback-protection.md)
- [Boot handoff](../kernel/boot-handoff.md)
