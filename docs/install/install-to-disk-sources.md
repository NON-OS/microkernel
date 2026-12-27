# Install to disk: where this comes from

The code behind [Install to disk](install-to-disk.md) and
[What is written](install-to-disk-written.md), section by section.

## The sources

- Start the installer
  - What the installer writes: `INTRO`, [`userland/capsule_install/src/install/ui/screens/welcome.rs:36`](../../userland/capsule_install/src/install/ui/screens/welcome.rs#L36 "INTRO").
  - Mode starts on Install on an install boot: `install_boot` and `mode_sel`, [`userland/capsule_setup_wizard/src/state.rs:85-105`](../../userland/capsule_setup_wizard/src/state.rs#L85-L105 "mode_sel").
  - Kept answers open the installer at once: `install_boot`, [`userland/capsule_setup_wizard/src/main.rs:40-42`](../../userland/capsule_setup_wizard/src/main.rs#L40-L42 "install_boot").
  - Install on the Mode step hands over the screen on any boot: `Ended::Installer`, [`src/userspace/init/supervisor/after_setup.rs:38-45`](../../src/userspace/init/supervisor/after_setup.rs#L38-L45 "Installer").
  - The Install app the shell opens by its label: [`userland/capsule_desktop_shell/src/state/apps/table.rs:40`](../../userland/capsule_desktop_shell/src/state/apps/table.rs#L40 "Install").
  - Leaving the installer starts the desktop: `spawn_post_wizard`, [`src/userspace/init/supervisor/after_install.rs:45-48`](../../src/userspace/init/supervisor/after_install.rs#L45-L48 "spawn_post_wizard").
  - A kernel without the installer stops: `refuse_install_without_installer`, [`src/kernel_core/init/entry/install_refusal.rs:38-43`](../../src/kernel_core/init/entry/install_refusal.rs#L38-L43 "refuse_install_without_installer").
- The screens
  - Screen order and titles: `Screen` and `title`, [`userland/capsule_install/src/install/state/screen.rs:36-58`](../../userland/capsule_install/src/install/state/screen.rs#L36-L58 "title"); the titles of the update row: `kept_title`, [`userland/capsule_install/src/install/state/screen.rs:52-59`](../../userland/capsule_install/src/install/state/screen.rs#L52-L59 "kept_title"), chosen by `title`, [`userland/capsule_install/src/install/state/choice.rs:81-88`](../../userland/capsule_install/src/install/state/choice.rs#L81-L88 "title").
  - The prepare line on a boot from an installed NØNOS, and P: `prepare_row`, [`userland/capsule_install/src/install/ui/screens/welcome_prepare.rs:34`](../../userland/capsule_install/src/install/ui/screens/welcome_prepare.rs#L34 "prepare_row"), and `on_start_key`, [`userland/capsule_install/src/install/event/start.rs:35-38`](../../userland/capsule_install/src/install/event/start.rs#L35-L38 "Screen").
  - The disk block of Confirm, amber when something will be lost: `block`, [`userland/capsule_install/src/install/ui/disk.rs:69`](../../userland/capsule_install/src/install/ui/disk.rs#L69 "block"); what is on the disk and what becomes of it: `fate`, [`userland/capsule_install/src/install/ui/screens/confirm_fate.rs:30`](../../userland/capsule_install/src/install/ui/screens/confirm_fate.rs#L30 "fate").
  - The two rows of the update: `ROWS`, [`userland/capsule_install/src/install/ui/screens/confirm.rs:34`](../../userland/capsule_install/src/install/ui/screens/confirm.rs#L34 "ROWS").
  - The disk named on Stopped: `disk_text`, [`userland/capsule_install/src/install/ui/screens/failed_request.rs:31`](../../userland/capsule_install/src/install/ui/screens/failed_request.rs#L31 "disk_text").
  - The keys at the foot of each screen: `keys`, [`userland/capsule_install/src/install/ui/keys.rs:36`](../../userland/capsule_install/src/install/ui/keys.rs#L36 "keys").
  - Proof marks: `Mark`, `userland/capsule_install/src/install/proofs/mark.rs:19-31`.
  - Nothing touches the disk before Confirm: `prepare`, [`userland/capsule_install/src/install/job/prepare.rs:26-47`](../../userland/capsule_install/src/install/job/prepare.rs#L26-L47 "prepare"), which reads and plans only (`plan_for`, [`userland/capsule_install/src/install/job/plan.rs:35-66`](../../userland/capsule_install/src/install/job/plan.rs#L35-L66 "plan_for")), and `start`, [`userland/capsule_install/src/install/job/start.rs:33-49`](../../userland/capsule_install/src/install/job/start.rs#L33-L49 "start").
  - Escape on Welcome: `on_start_key`, [`userland/capsule_install/src/install/event/start.rs:32-34`](../../userland/capsule_install/src/install/event/start.rs#L32-L34 "on_start_key").
  - Escape while writing, no key while reading back: `stoppable`, [`userland/capsule_install/src/install/event/router.rs:80-81`](../../userland/capsule_install/src/install/event/router.rs#L80-L81 "stoppable"), and `stoppable`, [`userland/capsule_install/src/install/event/cancel.rs:31-37`](../../userland/capsule_install/src/install/event/cancel.rs#L31-L37 "stoppable"); an update until its last write: `stoppable`, [`userland/nonos_disk/src/session/start.rs:65-70`](../../userland/nonos_disk/src/session/start.rs#L65-L70 "stoppable"), and `keep_queue`, [`userland/nonos_disk/src/session/queue_keep.rs:67-75`](../../userland/nonos_disk/src/session/queue_keep.rs#L67-L75 "stoppable").
  - Escape and Enter on Done and Stopped: `on_after_key`, [`userland/capsule_install/src/install/event/after.rs:31-58`](../../userland/capsule_install/src/install/event/after.rs#L31-L58 "on_after_key").
- Which disks are offered
  - What a row says the disk holds: `Contents`, [`userland/nonos_blk_client/src/disks/probe.rs:32-41`](../../userland/nonos_blk_client/src/disks/probe.rs#L32-L41 "Contents").
  - The boot stick left off, a loader copy withheld: `By::Partition` and `withheld`, [`userland/nonos_blk_client/src/disks/scan.rs:50-51`](../../userland/nonos_blk_client/src/disks/scan.rs#L50-L51 "withheld"), [`userland/nonos_blk_client/src/disks/rows.rs:67-81`](../../userland/nonos_blk_client/src/disks/rows.rs#L67-L81 "withheld").
  - A driver that did not come up: `fault`, [`userland/nonos_blk_client/src/disks/fault.rs:27-41`](../../userland/nonos_blk_client/src/disks/fault.rs#L27-L41 "fault").
  - First sectors that did not read: `unread`, [`userland/nonos_blk_client/src/disks/probe.rs:56-69`](../../userland/nonos_blk_client/src/disks/probe.rs#L56-L69 "unread").
  - The drivers asked: `ALL` and `serves`, `userland/nonos_blk_client/src/driver/table.rs`; the capsules an image carries: `shipped`, [`tools/nix/image.nix:64-67`](../../tools/nix/image.nix#L64-L67 "shipped").
  - Looking again: `EVERY_MS` and `due`, [`userland/capsule_install/src/install/rescan.rs:27-32`](../../userland/capsule_install/src/install/rescan.rs#L27-L32 "EVERY_MS").
  - The RST or VMD hint: `RAID`, [`userland/capsule_install/src/install/ui/screens/disks.rs:40`](../../userland/capsule_install/src/install/ui/screens/disks.rs#L40 "RAID"), and `raid_hides_disks`, [`userland/nonos_blk_client/src/disks/survey_count.rs:31-36`](../../userland/nonos_blk_client/src/disks/survey_count.rs#L31-L36 "raid_hides_disks").
- The confirmation word
  - The word: `confirm_word`, [`userland/nonos_blk_client/src/disks/confirm.rs:31-36`](../../userland/nonos_blk_client/src/disks/confirm.rs#L31-L36 "confirm_word"), and `serial_word`, [`userland/nonos_blk_client/src/disks/word.rs:28-32`](../../userland/nonos_blk_client/src/disks/word.rs#L28-L32 "serial_word").
  - Lower case, and Enter waits for the word and the plan: `on_confirm_key`, [`userland/capsule_install/src/install/event/confirm.rs:28-71`](../../userland/capsule_install/src/install/event/confirm.rs#L28-L71 "on_confirm_key").
  - The line above the field, and Enter named only for the right word: `word` and `word_right`, [`userland/capsule_install/src/install/ui/screens/confirm_word.rs:34`](../../userland/capsule_install/src/install/ui/screens/confirm_word.rs#L34 "word_right").
- What is refused before anything is written
  - Too small: `DiskTooSmall`, [`userland/nonos_disk/src/writer/error_text.rs:30-35`](../../userland/nonos_disk/src/writer/error_text.rs#L30-L35 "DiskTooSmall"), and `needed`, [`userland/nonos_disk/src/layout/plan.rs:47-51`](../../userland/nonos_disk/src/layout/plan.rs#L47-L51 "needed").
  - Blocks that are not 512 bytes: `refusal`, [`userland/nonos_blk_client/src/disks/describe.rs:50-56`](../../userland/nonos_blk_client/src/disks/describe.rs#L50-L56 "refusal").
  - Store still loading, no entropy, no driver: `plan_for`, [`userland/capsule_install/src/install/job/plan.rs:35-66`](../../userland/capsule_install/src/install/job/plan.rs#L35-L66 "plan_for").
- What is written
  - The layout: `nonos_disk_map`, [`userland/nonos_disk/src/lib.rs:28-37`](../../userland/nonos_disk/src/lib.rs#L28-L37 "nonos_disk_map"); `STORE_BASE_LBA`, `PLAN_LBA` and `DATA_FLOOR`, [`userland/nonos_disk_map/src/places.rs:62-72`](../../userland/nonos_disk_map/src/places.rs#L62-L72 "DATA_FLOOR"); `Layout::plan`, [`userland/nonos_disk/src/layout/plan.rs:49-66`](../../userland/nonos_disk/src/layout/plan.rs#L49-L66 "DATA_FLOOR"); `esp_sectors_for`, [`userland/nonos_disk/src/layout/plan.rs:41-44`](../../userland/nonos_disk/src/layout/plan.rs#L41-L44 "esp_sectors_for").
  - The files of the ESP: `tree`, [`userland/nonos_disk/src/image/nonos.rs:55-69`](../../userland/nonos_disk/src/image/nonos.rs#L55-L69 "tree").
  - Loader and kernel read back from the kernel: `mk_install_source`, [`userland/capsule_install/src/install/source/load.rs:99-104`](../../userland/capsule_install/src/install/source/load.rs#L99-L104 "mk_install_source").
  - What the store carries, in order: `gather` and `linux_data`, [`userland/nonos_disk/src/carry/gather.rs:96-105`](../../userland/nonos_disk/src/carry/gather.rs#L96-L105 "linux_data").
  - The store written as given: `block_device::write_store`, [`src/syscall/microkernel/store_write.rs:74`](../../src/syscall/microkernel/store_write.rs#L74 "write_store").
  - Key header cleared, header ring zeroed: `state_jobs`, [`userland/nonos_disk/src/session/queue_state.rs:35-55`](../../userland/nonos_disk/src/session/queue_state.rs#L35-L55 "state_jobs").
  - The order of the writes: `queue`, [`userland/nonos_disk/src/session/queue.rs:60-78`](../../userland/nonos_disk/src/session/queue.rs#L60-L78 "queue").
- What an update writes
  - The ESP over the extent the disk has, the GUIDs of the table kept: `Plan::keep`, [`userland/nonos_disk/src/session/plan_keep.rs:30-47`](../../userland/nonos_disk/src/session/plan_keep.rs#L30-L47 "Plan").
  - What it writes, in what order, and what it leaves: `keep_queue`, [`userland/nonos_disk/src/session/queue_keep.rs:48-75`](../../userland/nonos_disk/src/session/queue_keep.rs#L48-L75 "keep_queue"); nothing outside the ESP and the store: `an_update_writes_nothing_but_the_boot_partition_and_the_store`, [`userland/nonos_disk/tests/an_update_writes_the_system_part_alone.rs:40-67`](../../userland/nonos_disk/tests/an_update_writes_the_system_part_alone.rs#L40-L67 "an_update_writes_nothing_but_the_boot_partition_and_the_store").
  - The answers of Setup from the store of the disk itself when they check: `DiskAnswers::new`, [`userland/nonos_disk/src/keep/source.rs:37-43`](../../userland/nonos_disk/src/keep/source.rs#L37-L43 "DiskAnswers").
  - The table, extents and plan an update needs: `read_table`, [`userland/nonos_disk/src/keep/table.rs:38-63`](../../userland/nonos_disk/src/keep/table.rs#L38-L63 "read_table"), `header_holds`, [`userland/nonos_disk/src/keep/header.rs:33-45`](../../userland/nonos_disk/src/keep/header.rs#L33-L45 "header_holds"), `placed`, [`userland/nonos_disk/src/keep/places.rs:31-46`](../../userland/nonos_disk/src/keep/places.rs#L31-L46 "placed"), and `plan_inside`, [`userland/nonos_disk/src/keep/volume.rs:34-52`](../../userland/nonos_disk/src/keep/volume.rs#L34-L52 "plan_inside").
  - The ways of the key header and the handover: `key_state`, [`userland/nonos_disk/src/keep/key.rs:52-68`](../../userland/nonos_disk/src/keep/key.rs#L52-L68 "key_state").
  - The ESP files fitting the ESP there: `for_image`, [`userland/nonos_disk/src/keep/fit.rs:32-53`](../../userland/nonos_disk/src/keep/fit.rs#L32-L53 "for_image").
- How long it takes
  - 2 MiB per step: `BUDGET`, [`userland/capsule_install/src/install/job/work.rs:74`](../../userland/capsule_install/src/install/job/work.rs#L74 "BUDGET").
  - The write time on Done: `seconds`, [`userland/capsule_install/src/install/ui/screens/done.rs:86`](../../userland/capsule_install/src/install/ui/screens/done.rs#L86 "seconds").
- After the install
  - The fallback path: `tree`, [`userland/nonos_disk/src/image/nonos.rs:55-56`](../../userland/nonos_disk/src/image/nonos.rs#L55-L56 "tree").
  - The disk the loader came from is kept, and no other in its place: `selected`, [`src/hardware/block_device/select.rs:33-45`](../../src/hardware/block_device/select.rs#L33-L45 "selected"), and `settle`, [`src/hardware/block_device/settle.rs:33-46`](../../src/hardware/block_device/settle.rs#L33-L46 "settle"), by the rule `other_disk`, [`src/hardware/block_device/other_disk.rs:46-54`](../../src/hardware/block_device/other_disk.rs#L46-L54 "other_disk").
  - Which disk started, on the boot menu: `classify`, [`nonos-bootloader/src/loader/file/device_kind.rs:41-55`](../../nonos-bootloader/src/loader/file/device_kind.rs#L41-L55 "classify"), shown by `boot_from` in [`nonos-bootloader/src/bootmenu/model.rs:74`](../../nonos-bootloader/src/bootmenu/model.rs#L74 "boot_from").
  - First boot keys and formats the volume: `derive_for_kernel` and `mount_or_format`, [`src/security/tpm/machine_key/kernel_label.rs:37-41`](../../src/security/tpm/machine_key/kernel_label.rs#L37-L41 "derive_for_kernel"), and `volume_sectors`, [`src/fs/blockfs_volume/mount_or_format.rs:69`](../../src/fs/blockfs_volume/mount_or_format.rs#L69 "volume_sectors").
  - The EIO line on the serial console: `errno`, [`src/syscall/microkernel/data/errno.rs:30-53`](../../src/syscall/microkernel/data/errno.rs#L30-L53 "errno").
- Other installers in the tree
  - `install-cli` in `userland/tool_install/`: `nonos_install_cli`, [`userland/tool_install/Cargo.toml:11-21`](../../userland/tool_install/Cargo.toml#L11-L21 "nonos_install_cli"), built into the images by `installFeatures`, [`tools/nix/config.nix:46`](../../tools/nix/config.nix#L46 "installFeatures").
  - The `install` of the Terminal: `jobs::classify`, [`userland/capsule_terminal/src/command/builtin/tool.rs:73-74`](../../userland/capsule_terminal/src/command/builtin/tool.rs#L73-L74 "classify").
  - The console installer pending steps: `step_write_esp`, [`userland/capsule_nonos_install/src/arch/x86_64/asm/steps.S:39-40`](../../userland/capsule_nonos_install/src/arch/x86_64/asm/steps.S#L39-L40 "step_write_esp").
  - The package installer: `capsule_installer`, [`userland/capsule_installer/README.md:5-12`](../../userland/capsule_installer/README.md#L5-L12 "capsule_installer").

## See also

- [Install to disk](install-to-disk.md)
- [What is written](install-to-disk-written.md)
