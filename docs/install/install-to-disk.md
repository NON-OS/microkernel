# Install to disk

Put NONOS on a disk in this computer: how the installer picks the disk, what it writes there, what it refuses, and how you know the install worked.

## Start the installer

The installer is `capsule_install`. It writes the system this machine is running onto a disk you name, with its package [store](../overview/glossary-linux-personality.md#store) and an encrypted [data volume](../overview/glossary-claim-epoch.md#data-volume). There are three ways in:

- Boot the stick and choose `Install NØNOS` in the boot menu. Setup opens with Install chosen on its Mode step. When you finish the Review step, the installer takes the whole screen, with no desktop behind it. If the stick kept its answers under an earlier release, setup does not run and the installer opens at once.
- Choose `Install to this computer` on the Mode step of setup, on any boot that runs setup.
- From the desktop, type `open install` in a Terminal ([`userland/capsule_terminal/src/command/builtin/nox/run.rs:33`](../../userland/capsule_terminal/src/command/builtin/nox/run.rs#L33 "launch_named"); `install` alone is the package command), or in a live session choose `Install NONOS` in the offer the desktop shows ([`userland/capsule_desktop_shell/src/server/handlers/live_prompt/click.rs:20-21`](../../userland/capsule_desktop_shell/src/server/handlers/live_prompt/click.rs#L20-L21 "INSTALLER")). The installer then runs in a window. No image has the Install tile of the dock ([`userland/capsule_desktop_shell/Capsule.mk:33-40`](../../userland/capsule_desktop_shell/Capsule.mk#L33-L40 "desktop-dock")).

If you leave the full-screen installer without installing, the desktop starts, and the kernel log says `[INIT] installer ended without a restart; starting the desktop`. A kernel built without the installer stops an install boot with `Install NONOS: this image has no installer`, before anything starts.

## The screens

```mermaid
stateDiagram-v2
  Welcome --> Proofs
  Proofs --> Disks
  Disks --> Confirm
  Confirm --> Writing
  Writing --> Verifying
  Verifying --> Done
  Writing --> Failed
  Verifying --> Failed
  Failed --> Disks
```

The screens run in a fixed order. Nothing touches the disk before you press Enter on Confirm.

1. Welcome, titled `Install NØNOS on this computer`. Read what will be written: the loader and kernel sizes, the kernel measurement, the boot verdict, the firmware [Secure Boot](../overview/glossary-rollback-index.md#secure-boot) state and the [TPM](../overview/glossary-stark-proof.md#tpm). Press Enter. On a boot from an installed NØNOS, a row under them offers `Prepare this computer for an update`, which P runs ([Update](update.md#update-and-keep-your-data)).
2. Proofs, titled `What this boot proved`. Read what each proof found. `VERIFIED` and `FAILED` are verdicts a check reached. `SELF-REPORTED` is a pass on the loader word alone, with nothing measuring it. `NOT VERIFIED`, `NOT CHECKED` and `UNKNOWN` are not passes. Press Enter to list the disks.
3. Disks, titled `Choose the disk`. Choose a disk with Up and Down, press `r` to look again, and press Enter.
4. Confirm, titled `Everything on this disk will be erased`. Read what is erased and written, type the disk word, and press Enter. On a NØNOS disk whose data an update can keep, Confirm offers `Update NØNOS (keep my data)` and `Erase everything and install` instead, and on the update row it is titled `Your data volume will be kept` ([Update](update.md#update-and-keep-your-data)).
5. Writing, titled `Writing`. Watch the bar. Escape stops the write only until the new partition table starts, and leaves a disk with no partition table. An update writes no table: Escape stops it until its last write, and leaves the data as it was.
6. Verifying, titled `Reading back`. Every sector written is read back and compared. This cannot be stopped.
7. Done, titled `Installed`, or `Updated` after an update. Remove the USB stick, then press Enter to restart.

The Failed screen, titled `Stopped`, says what happened and what to do. Enter there looks at the disks again and goes back to them.

Escape steps back. On Welcome and on Stopped it closes the installer, and on Done it closes a windowed installer. While the disk is written, Escape only stops the write early; during the read-back no key does anything.

## Which disks are offered

The Disks screen lists every disk the NVMe, SATA, virtio-blk, eMMC (Intel SDHCI) and UFS drivers serve. The installer has listed an eMMC and a UFS disk under QEMU; no install onto either is recorded in this release ([storage coverage](../hardware/coverage-storage.md)). Each row gives the model or the bus, the size, the serial, the block size when it is not 512 bytes, and what the disk holds now: `blank`, `NONOS installed`, `another system (GPT)`, `another system (MBR)`, `holds data, but no partition table NONOS knows` or `did not answer a read`.

Some rows are not targets, and say why:

- The stick this boot came from is left off the list, by the loader record of its partition.
- A disk that holds a copy of the running loader, with no such record to tell it from the stick, reads `holds the loader this boot ran, so it may be the boot disk: not offered`.
- A controller that gave no disk reads, for example, `SATA controller found, no disk on it (empty, or its driver did not start)`. Many laptops have a SATA controller with nothing on it beside an NVMe disk; that line is then expected and harmless.
- A disk whose first sectors do not read reads `its first sectors did not read:` with the driver status, and `not offered`.

USB disks never appear: the list asks those three drivers only. While the list has nothing to install to, or a driver is missing, it looks again every two seconds, or after four times as long as the last look took when that is longer. Press `r` to look at once. With no disk and an Intel RST or VMD controller on the bus, the screen says `Intel RST/VMD is on: set the BIOS storage mode to AHCI (or turn VMD off), then boot this stick again.` It adds that a Windows already on the computer may need switching to AHCI first, or it will not start after the change.

## The confirmation word

The Confirm screen names the disk again, says what erasing it destroys, lists every region it erases and writes, and shows the word to type beside the field: `the word is` and the word. The word is the last four characters of the disk serial, in lower case, when they are printable. Otherwise it is the bus name, `nvme`, `sata` or `virtio`, with the instance number after it past the first, as in `sata1`.

What you type is turned to lower case. Enter does nothing until the word matches and the plan for the disk is made, so no single key can start an erase.

## What is refused before anything is written

The installer makes the whole plan when you choose the disk, and says on the Confirm screen why a disk cannot take NONOS:

| Message | Why |
|---|---|
| `the disk holds ...; NONOS needs a disk of at least ... (2177 MiB)` | the disk is smaller than 2177 MiB, the floor for every image whose boot files fit in 1 GiB |
| `this disk uses 4096-byte blocks, and NONOS lays its partition table out in 512-byte ones, which firmware would not find here` | the disk logical blocks are not 512 bytes |
| `this boot store is still loading; choose the disk again` | the running store is not loaded yet, so what it carries is not all there |
| `the kernel gave no entropy for the identifiers` and an errno | no randomness for the disk and partition GUIDs |
| `that disk has no working driver` | the row is not a disk the installer can write |

## What is written

The disk gets a GPT with four partitions, laid out in 512-byte sectors:

| Sectors | Partition | What it holds |
|---|---|---|
| 0 to 33 | | the protective MBR and the primary GPT |
| 256 to 245,759 | `NONOS-STORE` | the package store |
| 245,760 to 262,143 | `NONOS-PLAN` | the [disk plan](../overview/glossary-claim-epoch.md#disk-plan) naming the data volume, then the key header, cleared |
| 262,144 to the ESP | `NONOS-DATA` | the data volume, everything between the plan and the ESP |
| 1 GiB, or whole MiBs more for larger boot files, ending on the last MiB boundary before the backup GPT | `NONOS-ESP` | the boot files |
| the last 33 sectors | | the backup GPT |

The [ESP](../overview/glossary-dma-pool.md#esp) holds `EFI/BOOT/BOOTX64.EFI`, then `kernel.bin`, `bootloader.trailer`, `boot_root.approval`, `boot.cfg` and, when the running image has one, `kernel.approval` under `EFI/nonos/`, and `startup.nsh` at the top. The loader and kernel bytes are the ones the loader verified on this boot and handed to the kernel, read back from the kernel and not read again from the stick.

The store carries, in this order, while it has room: the answers of setup and their marker, the wallpapers those answers keep, the signed programs under `/linux/` and then `/capsules/`, each program whole or not at all, then the files the Linux programs read. Nothing else from the running session is carried: files you made, the consent to run installed software and remembered Wi-Fi networks stay behind. The store is not encrypted: the kernel writes it to the disk as it is given.

The data volume is the encrypted part. The installer clears its key header and zeroes its header ring, so the first boot from the disk keys the volume with the TPM and formats it.

The installer is not a secure wipe. It first wipes the old partition tables and the kernel markers, then writes the ESP, the zeroed header ring and key header, the store, the disk plan and the new tables, in that order. The rest of the data region is not overwritten: what the disk held there stays on it until the new volume writes over it. NONOS never reads those old bytes, but they are not destroyed.

### What an update writes

An update, `Update NØNOS (keep my data)` on the Confirm screen, writes less. It lays the same ESP over the `NONOS-ESP` the disk already has, and the new store over `NONOS-STORE`, and writes nothing to sectors 0 to 33, `NONOS-PLAN`, `NONOS-DATA` or the backup GPT: the table, its GUIDs, the disk plan, the key header and the data volume stay as they are. It first clears the first sectors of the ESP and the header of the store, then writes the tables, directories and files of the ESP, then the store with its header last, and the first sectors of the ESP last of all, so no firmware finds a volume to boot there until the update is whole. Its store carries what that of an install does, but the answers of setup come from the store of the disk itself when they are there and check. Nothing else the old store held carries over, and neither the bytes of the old store nor those of the old ESP past what the update writes are destroyed. [Update](update.md) has the steps.

The installer offers an update only on a disk whose table, extents and plan are the ones above, and whose key header says a new release opens the data volume: a passphrase, or a TPM key wrapped under the release-approved chain with the handover the installed system leaves when it is prepared. The new release ESP files must fit the `NONOS-ESP` there.

## How long it takes

The write and the read-back move 2 MiB per step. The screen shows the percentage, the bytes and the rate the disk acknowledged, and the Done screen gives the write time in seconds. This release records no typical duration.

## After the install

The Done screen says `Remove the USB stick, then press Enter to restart.`

1. Remove the USB stick.
2. Press Enter. The machine restarts.
3. If the machine does not start NONOS from the disk, choose that disk in the firmware boot menu.

The installer writes no firmware boot entry: the firmware finds the loader at the fallback path `EFI/BOOT/BOOTX64.EFI`. The installed disk shows the same boot menu as the stick, because it carries the same loader. The stick has to come out because the firmware may start it again instead of the disk. The kernel keeps the disk the loader was read from, and never another NONOS disk in its place: a boot from the stick is a stick session, amnesic and with setup, however the internal disk is set up. When the kernel cannot drive the stick, it reads the copy the loader made of the store of the stick, keeps nothing, and says `[BLOCK] the disk this boot came from is not driven` once on the serial console. The platform panel of the boot menu says which disk started: `STARTING FROM` is `USB STICK`, `INTERNAL DISK` for an NVMe or SATA disk, or `THIS DISK` for any other.

On its first boot, the first time a program asks for the data volume, the kernel finds the cleared key header, derives the volume key from the TPM and formats the volume, and the log says `[DATA] formatted a volume of` with its size in sectors. Without a TPM the volume stays closed: the program gets EIO, and the serial console says `[DATA] refused with EIO: MachineKey(...)`. The `[DATA] no machine key` line of the kernel itself goes to its structured log, which nothing installs in this release, so it does not print. Setup does not run there when the answers of setup came with the store.

Installing to an internal NVMe disk and booting from it was reported on real hardware. Works on an x86_64 laptop (Intel Gemini Lake, 8 GB), hardware report of 6 October 2026; the image commit was not recorded.

## Other installers in the tree

- `install-cli` is the installer as a command-line program, built on the same disk and block crates and built into the images. No command in this release runs it: the Terminal command `install` goes to the Marketplace installer.
- `capsule_nonos_install` is a console installer that no image carries. Its last four steps print `pending` and write nothing.
- `capsule_installer` installs Marketplace packages into the store. It owns no storage device and never lays out a disk.

## Where this comes from

- Start the installer
  - What the installer writes: `INTRO`, [`userland/capsule_install/src/install/ui/screens/welcome.rs:32-33`](../../userland/capsule_install/src/install/ui/screens/welcome.rs#L32-L33 "INTRO").
  - Mode starts on Install on an install boot: `mode_sel`, [`userland/capsule_setup_wizard/src/state.rs:85`](../../userland/capsule_setup_wizard/src/state.rs#L85 "mode_sel").
  - Kept answers open the installer at once: `install_boot`, [`userland/capsule_setup_wizard/src/main.rs:40-42`](../../userland/capsule_setup_wizard/src/main.rs#L40-L42 "install_boot").
  - Install on the Mode step hands over the screen on any boot: `Ended::Installer`, [`src/userspace/init/supervisor/after_setup.rs:38-45`](../../src/userspace/init/supervisor/after_setup.rs#L38-L45 "Installer").
  - The Install app the shell opens by its label: [`userland/capsule_desktop_shell/src/state/apps/table.rs:40`](../../userland/capsule_desktop_shell/src/state/apps/table.rs#L40 "Install").
  - Leaving the installer starts the desktop: `spawn_post_wizard`, [`src/userspace/init/supervisor/after_install.rs:45-48`](../../src/userspace/init/supervisor/after_install.rs#L45-L48 "spawn_post_wizard").
  - A kernel without the installer stops: `refuse_install_without_installer`, [`src/kernel_core/init/entry/install_refusal.rs:38-43`](../../src/kernel_core/init/entry/install_refusal.rs#L38-L43 "refuse_install_without_installer").
- The screens
  - Screen order and titles: `Screen` and `title`, [`userland/capsule_install/src/install/state/screen.rs:36-58`](../../userland/capsule_install/src/install/state/screen.rs#L36-L58 "title"); the titles of the update row: `kept_title`, [`userland/capsule_install/src/install/state/screen.rs:52-59`](../../userland/capsule_install/src/install/state/screen.rs#L52-L59 "kept_title"), chosen by `title`, [`userland/capsule_install/src/install/state/choice.rs:56-63`](../../userland/capsule_install/src/install/state/choice.rs#L56-L63 "title").
  - The prepare row on a boot from an installed NØNOS, and P: `prepare_row`, [`userland/capsule_install/src/install/ui/screens/welcome_prepare.rs:35-46`](../../userland/capsule_install/src/install/ui/screens/welcome_prepare.rs#L35-L46 "prepare_row"), and `on_start_key`, [`userland/capsule_install/src/install/event/start.rs:35-38`](../../userland/capsule_install/src/install/event/start.rs#L35-L38 "Screen").
  - The two rows of the update: `ROWS`, [`userland/capsule_install/src/install/ui/screens/confirm_choice.rs:33-36`](../../userland/capsule_install/src/install/ui/screens/confirm_choice.rs#L33-L36 "ROWS").
  - Proof marks: `Mark`, `userland/capsule_install/src/install/proofs/mark.rs:19-31`.
  - Nothing touches the disk before Confirm: `prepare`, [`userland/capsule_install/src/install/job/prepare.rs:26-47`](../../userland/capsule_install/src/install/job/prepare.rs#L26-L47 "prepare"), which reads and plans only (`plan_for`, [`userland/capsule_install/src/install/job/plan.rs:34-62`](../../userland/capsule_install/src/install/job/plan.rs#L34-L62 "plan_for")), and `start`, [`userland/capsule_install/src/install/job/start.rs:30-38`](../../userland/capsule_install/src/install/job/start.rs#L30-L38 "start").
  - Escape on Welcome: `on_start_key`, [`userland/capsule_install/src/install/event/start.rs:32-34`](../../userland/capsule_install/src/install/event/start.rs#L32-L34 "on_start_key").
  - Escape while writing, no key while reading back: `stoppable`, [`userland/capsule_install/src/install/event/router.rs:67-68`](../../userland/capsule_install/src/install/event/router.rs#L67-L68 "stoppable"), and `stoppable`, [`userland/capsule_install/src/install/event/cancel.rs:30-36`](../../userland/capsule_install/src/install/event/cancel.rs#L30-L36 "stoppable"); an update until its last write: `stoppable`, [`userland/nonos_disk/src/session/start.rs:59-64`](../../userland/nonos_disk/src/session/start.rs#L59-L64 "stoppable"), and `keep_queue`, [`userland/nonos_disk/src/session/queue_keep.rs:65-72`](../../userland/nonos_disk/src/session/queue_keep.rs#L65-L72 "stoppable").
  - Escape and Enter on Done and Stopped: `on_after_key`, [`userland/capsule_install/src/install/event/after.rs:31-47`](../../userland/capsule_install/src/install/event/after.rs#L31-L47 "on_after_key").
- Which disks are offered
  - What a row says the disk holds: `Contents`, [`userland/nonos_blk_client/src/disks/probe.rs:32-41`](../../userland/nonos_blk_client/src/disks/probe.rs#L32-L41 "Contents").
  - The boot stick left off, a loader copy withheld: `By::Partition` and `withheld`, [`userland/nonos_blk_client/src/disks/scan.rs:50-51`](../../userland/nonos_blk_client/src/disks/scan.rs#L50-L51 "withheld"), [`userland/nonos_blk_client/src/disks/rows.rs:46-60`](../../userland/nonos_blk_client/src/disks/rows.rs#L46-L60 "withheld").
  - A driver that did not come up: `fault`, [`userland/nonos_blk_client/src/disks/fault.rs:27-41`](../../userland/nonos_blk_client/src/disks/fault.rs#L27-L41 "fault").
  - First sectors that did not read: `unread`, [`userland/nonos_blk_client/src/disks/probe.rs:56-69`](../../userland/nonos_blk_client/src/disks/probe.rs#L56-L69 "unread").
  - The drivers asked: `ALL` and `serves`, `userland/nonos_blk_client/src/driver/table.rs`; the capsules an image carries: `shipped`, [`tools/nix/image.nix:64-67`](../../tools/nix/image.nix#L64-L67 "shipped").
  - Looking again: `EVERY_MS` and `due`, [`userland/capsule_install/src/install/rescan.rs:27-32`](../../userland/capsule_install/src/install/rescan.rs#L27-L32 "EVERY_MS").
  - The RST or VMD hint: `RAID`, [`userland/capsule_install/src/install/ui/screens/disks.rs:36`](../../userland/capsule_install/src/install/ui/screens/disks.rs#L36 "RAID"), and `raid_hides_disks`, [`userland/nonos_blk_client/src/disks/survey_count.rs:31-36`](../../userland/nonos_blk_client/src/disks/survey_count.rs#L31-L36 "raid_hides_disks").
- The confirmation word
  - The word: `confirm_word`, [`userland/nonos_blk_client/src/disks/confirm.rs:31-47`](../../userland/nonos_blk_client/src/disks/confirm.rs#L31-L47 "confirm_word"), and `serial_word`, [`userland/nonos_blk_client/src/disks/word.rs:28-32`](../../userland/nonos_blk_client/src/disks/word.rs#L28-L32 "serial_word").
  - Lower case, and Enter waits for the word and the plan: `on_confirm_key`, [`userland/capsule_install/src/install/event/confirm.rs:28-69`](../../userland/capsule_install/src/install/event/confirm.rs#L28-L69 "on_confirm_key").
- What is refused before anything is written
  - Too small: `DiskTooSmall`, [`userland/nonos_disk/src/writer/error_text.rs:30-35`](../../userland/nonos_disk/src/writer/error_text.rs#L30-L35 "DiskTooSmall"), and `needed`, [`userland/nonos_disk/src/layout/plan.rs:47-51`](../../userland/nonos_disk/src/layout/plan.rs#L47-L51 "needed").
  - Blocks that are not 512 bytes: `refusal`, [`userland/nonos_blk_client/src/disks/describe.rs:50-56`](../../userland/nonos_blk_client/src/disks/describe.rs#L50-L56 "refusal").
  - Store still loading, no entropy, no driver: `plan_for`, [`userland/capsule_install/src/install/job/plan.rs:34-62`](../../userland/capsule_install/src/install/job/plan.rs#L34-L62 "plan_for").
- What is written
  - The layout: `nonos_disk_map`, [`userland/nonos_disk/src/lib.rs:28-37`](../../userland/nonos_disk/src/lib.rs#L28-L37 "nonos_disk_map"); `STORE_BASE_LBA`, `PLAN_LBA` and `DATA_FLOOR`, [`userland/nonos_disk_map/src/places.rs:62-72`](../../userland/nonos_disk_map/src/places.rs#L62-L72 "DATA_FLOOR"); `Layout::plan`, [`userland/nonos_disk/src/layout/plan.rs:49-66`](../../userland/nonos_disk/src/layout/plan.rs#L49-L66 "DATA_FLOOR"); `esp_sectors_for`, [`userland/nonos_disk/src/layout/plan.rs:41-44`](../../userland/nonos_disk/src/layout/plan.rs#L41-L44 "esp_sectors_for").
  - The files of the ESP: `tree`, [`userland/nonos_disk/src/image/nonos.rs:55-69`](../../userland/nonos_disk/src/image/nonos.rs#L55-L69 "tree").
  - Loader and kernel read back from the kernel: `mk_install_source`, [`userland/capsule_install/src/install/source/load.rs:99-104`](../../userland/capsule_install/src/install/source/load.rs#L99-L104 "mk_install_source").
  - What the store carries, in order: `gather` and `linux_data`, [`userland/nonos_disk/src/carry/gather.rs:96-105`](../../userland/nonos_disk/src/carry/gather.rs#L96-L105 "linux_data").
  - The store written as given: `block_device::write_store`, [`src/syscall/microkernel/store_write.rs:61`](../../src/syscall/microkernel/store_write.rs#L61 "write_store").
  - Key header cleared, header ring zeroed: `state_jobs`, [`userland/nonos_disk/src/session/queue_state.rs:31-46`](../../userland/nonos_disk/src/session/queue_state.rs#L31-L46 "state_jobs").
  - The order of the writes: `queue`, [`userland/nonos_disk/src/session/queue.rs:50-69`](../../userland/nonos_disk/src/session/queue.rs#L50-L69 "queue").
- What an update writes
  - The ESP over the extent the disk has, the GUIDs of the table kept: `Plan::keep`, [`userland/nonos_disk/src/session/plan_keep.rs:30-47`](../../userland/nonos_disk/src/session/plan_keep.rs#L30-L47 "Plan").
  - What it writes, in what order, and what it leaves: `keep_queue`, [`userland/nonos_disk/src/session/queue_keep.rs:46-72`](../../userland/nonos_disk/src/session/queue_keep.rs#L46-L72 "keep_queue"); nothing outside the ESP and the store: `an_update_writes_nothing_but_the_boot_partition_and_the_store`, [`userland/nonos_disk/tests/an_update_writes_the_system_part_alone.rs:40-67`](../../userland/nonos_disk/tests/an_update_writes_the_system_part_alone.rs#L40-L67 "an_update_writes_nothing_but_the_boot_partition_and_the_store").
  - The answers of Setup from the store of the disk itself when they check: `DiskAnswers::new`, [`userland/nonos_disk/src/keep/source.rs:37-43`](../../userland/nonos_disk/src/keep/source.rs#L37-L43 "DiskAnswers").
  - The table, extents and plan an update needs: `read_table`, [`userland/nonos_disk/src/keep/table.rs:38-63`](../../userland/nonos_disk/src/keep/table.rs#L38-L63 "read_table"), `header_holds`, [`userland/nonos_disk/src/keep/header.rs:33-45`](../../userland/nonos_disk/src/keep/header.rs#L33-L45 "header_holds"), `placed`, [`userland/nonos_disk/src/keep/places.rs:31-46`](../../userland/nonos_disk/src/keep/places.rs#L31-L46 "placed"), and `plan_inside`, [`userland/nonos_disk/src/keep/volume.rs:34-52`](../../userland/nonos_disk/src/keep/volume.rs#L34-L52 "plan_inside").
  - The ways of the key header and the handover: `key_state`, [`userland/nonos_disk/src/keep/key.rs:52-68`](../../userland/nonos_disk/src/keep/key.rs#L52-L68 "key_state").
  - The ESP files fitting the ESP there: `for_image`, [`userland/nonos_disk/src/keep/fit.rs:32-53`](../../userland/nonos_disk/src/keep/fit.rs#L32-L53 "for_image").
- How long it takes
  - 2 MiB per step: `BUDGET`, [`userland/capsule_install/src/install/job/work.rs:64`](../../userland/capsule_install/src/install/job/work.rs#L64 "BUDGET").
  - The write time on Done: `seconds`, [`userland/capsule_install/src/install/ui/screens/done.rs:49`](../../userland/capsule_install/src/install/ui/screens/done.rs#L49 "seconds").
- After the install
  - The fallback path: `tree`, [`userland/nonos_disk/src/image/nonos.rs:55-56`](../../userland/nonos_disk/src/image/nonos.rs#L55-L56 "tree").
  - The disk the loader came from is kept, and no other in its place: `selected`, [`src/hardware/block_device/select.rs:40-75`](../../src/hardware/block_device/select.rs#L40-L75 "selected"), and `settle`, [`src/hardware/block_device/settle.rs:33-46`](../../src/hardware/block_device/settle.rs#L33-L46 "settle"), by the rule `other_disk`, [`src/hardware/block_device/other_disk.rs:46-54`](../../src/hardware/block_device/other_disk.rs#L46-L54 "other_disk").
  - Which disk started, on the boot menu: `classify`, [`nonos-bootloader/src/loader/file/device_kind.rs:41-55`](../../nonos-bootloader/src/loader/file/device_kind.rs#L41-L55 "classify"), and `draw_platform`, [`nonos-bootloader/src/bootmenu/platform.rs:27-30`](../../nonos-bootloader/src/bootmenu/platform.rs#L27-L30 "draw_platform").
  - First boot keys and formats the volume: `derive_for_kernel` and `mount_or_format`, [`src/security/tpm/machine_key/kernel_label.rs:37-41`](../../src/security/tpm/machine_key/kernel_label.rs#L37-L41 "derive_for_kernel"), and `volume_sectors`, [`src/fs/blockfs_volume/mount_or_format.rs:69`](../../src/fs/blockfs_volume/mount_or_format.rs#L69 "volume_sectors").
  - The EIO line on the serial console: `errno`, [`src/syscall/microkernel/data/errno.rs:30-53`](../../src/syscall/microkernel/data/errno.rs#L30-L53 "errno").
- Other installers in the tree
  - `install-cli` in `userland/tool_install/`: `nonos_install_cli`, [`userland/tool_install/Cargo.toml:11-21`](../../userland/tool_install/Cargo.toml#L11-L21 "nonos_install_cli"), built into the images by `installFeatures`, [`tools/nix/config.nix:46`](../../tools/nix/config.nix#L46 "installFeatures").
  - The `install` of the Terminal: `jobs::classify`, [`userland/capsule_terminal/src/command/builtin/tool.rs:73-74`](../../userland/capsule_terminal/src/command/builtin/tool.rs#L73-L74 "classify").
  - The console installer pending steps: `step_write_esp`, [`userland/capsule_nonos_install/src/arch/x86_64/asm/steps.S:39-40`](../../userland/capsule_nonos_install/src/arch/x86_64/asm/steps.S#L39-L40 "step_write_esp").
  - The package installer: `capsule_installer`, [`userland/capsule_installer/README.md:5-12`](../../userland/capsule_installer/README.md#L5-L12 "capsule_installer").

## See also

- [First boot](first-boot.md)
- [Update](update.md)
- [Troubleshooting](troubleshooting.md)
- [Storage drivers](../drivers/storage/README.md)
- [Hardware support matrix](../hardware/MATRIX.md)
- [Device secrets and keys](../security/device-secrets-and-keys.md)
