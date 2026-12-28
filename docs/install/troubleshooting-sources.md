# Troubleshooting: where this comes from

The code behind [Troubleshooting](troubleshooting.md) and
[Setup, the installer and after installing](troubleshooting-setup.md),
section by section.

## The sources

- Collect what NONOS says
  - 30 seconds or a key: `HOLD_S` in [`nonos-bootloader/src/boot/util/reason.rs:21`](../../nonos-bootloader/src/boot/util/reason.rs#L21 "HOLD_S").
  - The title of the refusal and its parts: `Refusal` in [`nonos-bootloader/src/display/tui/model.rs:188`](../../nonos-bootloader/src/display/tui/model.rs#L188 "Refusal"), drawn by `refused` in [`nonos-bootloader/src/display/tui/screen/load.rs:259`](../../nonos-bootloader/src/display/tui/screen/load.rs#L259 "refused").
  - `log`, its words and `>`: `NEWEST` in [`userland/capsule_terminal/src/command/builtin/log_lines.rs:27-41`](../../userland/capsule_terminal/src/command/builtin/log_lines.rs#L27-L41 "NEWEST"), and its two refusals in `run` at [`userland/capsule_terminal/src/command/builtin/log_lines.rs:27-44`](../../userland/capsule_terminal/src/command/builtin/log_lines.rs#L27-L44 "NEWEST").
  - The first and the last 64 KiB: `HEAD` and `CAPACITY` in [`src/sys/serial/tail.rs:27-32`](../../src/sys/serial/tail.rs#L27-L32 "CAPACITY"), kept with `nonos-log-tail` or capsule serial output by `keep` in [`src/sys/serial/tail.rs:51-52`](../../src/sys/serial/tail.rs#L51-L52 "keep"); `hardened` and `airgapped` drop both, `standard` only the second: `tailFeatures` and each profile `drop` in [`tools/nix/config.nix:96-133`](../../tools/nix/config.nix#L96-L133 "tailFeatures").
  - The serial log of a headless boot: `serial` in [`tools/nonos_qemu/machine.py:76-77`](../../tools/nonos_qemu/machine.py#L76-L77 "serial").
- The firmware does not start the stick
  - The menu needs a graphics display: `run` in [`nonos-bootloader/src/bootmenu/run.rs:62-65`](../../nonos-bootloader/src/bootmenu/run.rs#L62-L65 "run").
  - So does a refusal screen: `show_error_screen` in [`nonos-bootloader/src/display/boot/error.rs:30-33`](../../nonos-bootloader/src/display/boot/error.rs#L30-L33 "show_error_screen").
  - The loader signed with the db key alone: `secure_boot` in [`tools/nonos_seal/chain.py:97-104`](../../tools/nonos_seal/chain.py#L97-L104 "secure_boot").
- The boot menu says Refused here
  - The names under each entry: `missing` in [`nonos-bootloader/src/display/tui/model.rs:89-104`](../../nonos-bootloader/src/display/tui/model.rs#L89-L104 "missing").
- The loader stops
  - The title from the start of the reason, or `Boot stopped`: `advice` in [`nonos-bootloader/src/display/boot/refusal/advice.rs:29-42`](../../nonos-bootloader/src/display/boot/refusal/advice.rs#L29-L42 "advice").
  - The kernel titles: `KERNEL` in [`nonos-bootloader/src/display/boot/refusal/kernel.rs:22-49`](../../nonos-bootloader/src/display/boot/refusal/kernel.rs#L22-L49 "KERNEL").
  - The rollback, policy and randomness titles: `PLATFORM` in [`nonos-bootloader/src/display/boot/refusal/platform.rs:21-77`](../../nonos-bootloader/src/display/boot/refusal/platform.rs#L21-L77 "PLATFORM").
  - The `Rollback: floor` reason: `enforce_floor` in [`nonos-bootloader/src/boot/crypto/rollback/floor.rs:30-53`](../../nonos-bootloader/src/boot/crypto/rollback/floor.rs#L30-L53 "enforce_floor").
  - The NX and 36-bit reasons: `verify_hardware_requirements` in [`nonos-bootloader/src/boot/security/hardware.rs:27-35`](../../nonos-bootloader/src/boot/security/hardware.rs#L27-L35 "verify_hardware_requirements").
  - A TPM needed for Hardened and Air-Gapped: `Floor::Refuse` in [`nonos-bootloader/src/boot/crypto/rollback/floor.rs:62-72`](../../nonos-bootloader/src/boot/crypto/rollback/floor.rs#L62-L72 "Refuse").
  - The floor not raised: `raise_failed` in [`nonos-bootloader/src/boot/crypto/rollback/raise.rs:35-47`](../../nonos-bootloader/src/boot/crypto/rollback/raise.rs#L35-L47 "raise_failed").
  - The per-key titles, never reached: `POLICY` in [`nonos-bootloader/src/display/boot/refusal/policy.rs:29`](../../nonos-bootloader/src/display/boot/refusal/policy.rs#L29 "POLICY"), against `enforce_policy` in [`nonos-bootloader/src/boot/security/policy.rs:28-39`](../../nonos-bootloader/src/boot/security/policy.rs#L28-L39 "enforce_policy").
- The kernel stops
  - `NONOS BOOT STOPPED`, a step and a detail: `stop` in [`src/boot/stop.rs:25-41`](../../src/boot/stop.rs#L25-L41 "TITLE").
  - The two loader checks: `refuse_unchecked_loader` in [`src/kernel_core/init/entry/loader_refusal.rs:34-52`](../../src/kernel_core/init/entry/loader_refusal.rs#L34-L52 "refuse_unchecked_loader").
  - No installer in the image: `refuse_install_without_installer` in [`src/kernel_core/init/entry/install_refusal.rs:38-51`](../../src/kernel_core/init/entry/install_refusal.rs#L38-L51 "refuse_install_without_installer").
- Programs that do not start
  - What each mode refuses: `refused` in [`src/kernel_core/process_spawn/capsule_spawn/runner/profile_refuse.rs:35-46`](../../src/kernel_core/process_spawn/capsule_spawn/runner/profile_refuse.rs#L35-L46 "refused").
  - The `[PROFILE]` line: `check` in [`src/kernel_core/process_spawn/capsule_spawn/runner/profile_gate.rs:32-51`](../../src/kernel_core/process_spawn/capsule_spawn/runner/profile_gate.rs#L32-L51 "check").
- Setup and Wi-Fi
  - `This card is not supported; use Ethernet or USB tethering`: `NoAirPath` in `userland/nonos_wifi_client/src/driver/stage.rs:60`.
  - The join lines: `join_text` in [`userland/nonos_wifi_client/src/driver/join_text.rs:18-37`](../../userland/nonos_wifi_client/src/driver/join_text.rs#L18-L37 "join_text").
  - Why a network was not remembered: `text` in [`userland/nonos_wifi_client/src/saved/error.rs:40-45`](../../userland/nonos_wifi_client/src/saved/error.rs#L40-L45 "text").
- The installer
  - The Welcome messages: `load` in [`userland/capsule_install/src/install/source/load.rs:52-65`](../../userland/capsule_install/src/install/source/load.rs#L52-L65 "load").
  - No disk, and RST or VMD: `NO_DISK` in [`userland/capsule_install/src/install/ui/screens/disks.rs:38`](../../userland/capsule_install/src/install/ui/screens/disks.rs#L38 "NO_DISK") and `RAID` in [`userland/capsule_install/src/install/ui/screens/disks.rs:40`](../../userland/capsule_install/src/install/ui/screens/disks.rs#L40 "RAID").
  - The boot disk not offered: `withheld` in [`userland/nonos_blk_client/src/disks/rows.rs:67-81`](../../userland/nonos_blk_client/src/disks/rows.rs#L67-L81 "withheld").
  - Too small, a refused transfer, a failed read-back: `WriteError` in [`userland/nonos_disk/src/writer/error_text.rs:26-41`](../../userland/nonos_disk/src/writer/error_text.rs#L26-L41 "WriteError").
  - 4096-byte blocks: `refusal` in [`userland/nonos_blk_client/src/disks/describe.rs:50-58`](../../userland/nonos_blk_client/src/disks/describe.rs#L50-L58 "refusal").
  - The store still loading: `store_settled` in [`userland/capsule_install/src/install/job/plan.rs:47-49`](../../userland/capsule_install/src/install/job/plan.rs#L47-L49 "store_settled").
  - Stopped by you: `Outcome` in [`userland/capsule_install/src/install/event/cancel.rs:47-65`](../../userland/capsule_install/src/install/event/cancel.rs#L47-L65 "Outcome").
  - The Stopped screen: `paint` in [`userland/capsule_install/src/install/ui/screens/failed.rs:42`](../../userland/capsule_install/src/install/ui/screens/failed.rs#L42 "paint"), the disk by `disk_text` in [`userland/capsule_install/src/install/ui/screens/failed_request.rs:31`](../../userland/capsule_install/src/install/ui/screens/failed_request.rs#L31 "disk_text").
- After installing
  - `[DATA] no machine key` and `MachineKey`: `open_machine_volume` in [`src/fs/blockfs_volume/open_machine.rs:36-40`](../../src/fs/blockfs_volume/open_machine.rs#L36-L40 "open_machine_volume").
  - `Unopenable`, and `[DATA] formatted a volume of` on the console: `mount_or_format` in [`src/fs/blockfs_volume/mount_or_format.rs:76-80`](../../src/fs/blockfs_volume/mount_or_format.rs#L76-L80 "Unopenable").
  - The live boot line: `LEAST` in [`src/fs/blockfs_volume/session.rs:37-47`](../../src/fs/blockfs_volume/session.rs#L37-L47 "LEAST").
  - The `refused with EIO` lines on the console: `ERRNO_IO` in [`src/syscall/microkernel/data/errno.rs:62-65`](../../src/syscall/microkernel/data/errno.rs#L62-L65 "ERRNO_IO").
  - The amnesic refusal: `require_persistent` in [`userland/capsule_vfs/src/server/handlers/persist_gate.rs:40-47`](../../userland/capsule_vfs/src/server/handlers/persist_gate.rs#L40-L47 "require_persistent").

## See also

- [Troubleshooting](troubleshooting.md)
- [Setup, the installer and after installing](troubleshooting-setup.md)
