# Boot modes: where this comes from

The code behind [Boot modes](boot-modes.md) and [What each entry changes](boot-modes-entries.md), and the loader handlers an entry runs.

## The sources

- The menu
  - No display boots Standard: `MenuAction::Timeout`, [`nonos-bootloader/src/bootmenu/run.rs:68`](../../nonos-bootloader/src/bootmenu/run.rs#L68 "Timeout"), [`nonos-bootloader/src/entry/action.rs:28`](../../nonos-bootloader/src/entry/action.rs#L28 "Timeout").
  - The entries, in order: `ENTRIES`, [`nonos-bootloader/src/bootmenu/entries.rs:41-70`](../../nonos-bootloader/src/bootmenu/entries.rs#L41-L70 "ENTRIES").
  - The default entry: `default_index`, [`nonos-bootloader/src/bootmenu/keys.rs:42-47`](../../nonos-bootloader/src/bootmenu/keys.rs#L42-L47 "default_index").
  - The countdown: `WAITS_S`, [`nonos-bootloader/src/setup/table.rs:353`](../../nonos-bootloader/src/setup/table.rs#L353 "WAITS_S"), as kernel setup chose it.
  - Quiet or menu first: `start_for` and `QUIET_EVERYWHERE`, `nonos-bootloader/src/bootmenu/start_rule.rs`; the plan and the key watch, `nonos-bootloader/src/bootmenu/watch.rs`; the menu after the checks, `nonos-bootloader/src/entry/late.rs`; the request a refusal leaves, `NonosMenuNext`, `nonos-bootloader/src/boot_entry/vars.rs`.
  - The keys: `special` and `printable`, [`nonos-bootloader/src/bootmenu/input.rs:47-58`](../../nonos-bootloader/src/bootmenu/input.rs#L47-L58 "printable"), and `apply`, [`nonos-bootloader/src/bootmenu/keys.rs:23-35`](../../nonos-bootloader/src/bootmenu/keys.rs#L23-L35 "apply").
  - The facts of the machine: `Machine`, [`nonos-bootloader/src/bootmenu/model.rs:63`](../../nonos-bootloader/src/bootmenu/model.rs#L63 "Machine").
  - What the verdict can name: `missing`, [`nonos-bootloader/src/display/tui/model.rs:89-103`](../../nonos-bootloader/src/display/tui/model.rs#L89-L103 "missing").
- What each entry changes
  - The checks lines: `STD`, [`nonos-bootloader/src/bootmenu/entries.rs:73`](../../nonos-bootloader/src/bootmenu/entries.rs#L73 "STD"), and `SecurityMode::Hardened`, [`nonos-bootloader/src/bootmenu/entries.rs:49-54`](../../nonos-bootloader/src/bootmenu/entries.rs#L49-L54 "Hardened").
  - The build floor is raised, never lowered: `policy_of`, [`nonos-bootloader/src/bootmenu/ready.rs:28-37`](../../nonos-bootloader/src/bootmenu/ready.rs#L28-L37 "policy_of").
  - The loader column of the table rests on the checks lines and on `missing`, which mirrors the loader policy check, [`nonos-bootloader/src/display/tui/model.rs:89-103`](../../nonos-bootloader/src/display/tui/model.rs#L89-L103 "missing"). The signature, Secure Boot and RNG checks themselves run in the loader verification module, which these pages do not cover; the TPM and rollback rules are read from the code.
  - The modes that need a TPM: `requires_tpm`, [`nonos-bootloader/src/menu/types/mode.rs:57-60`](../../nonos-bootloader/src/menu/types/mode.rs#L57-L60 "requires_tpm").
  - Air-Gapped without a readable floor: `Floor::Refuse`, [`nonos-bootloader/src/boot/crypto/rollback/floor.rs:62-72`](../../nonos-bootloader/src/boot/crypto/rollback/floor.rs#L62-L72 "Refuse").
  - A floor above the kernel index: `Floor::Held`, `nonos-bootloader/src/boot/crypto/rollback/floor.rs:30-40`.
  - Hardened is Standard to the kernel: `network` and `minimal`, [`src/boot/handoff/api/profile.rs:50-58`](../../src/boot/handoff/api/profile.rs#L50-L58 "minimal").
  - What the spawn gate refuses: `NETWORK_TOOLS`, the card table and `NOT_SAFE`, [`src/kernel_core/process_spawn/capsule_spawn/runner/profile_refuse.rs:24-44`](../../src/kernel_core/process_spawn/capsule_spawn/runner/profile_refuse.rs#L24-L44 "NOT_SAFE"); every audio capsule on `NOT_SAFE` is proven by `userland/kernel_proofs/src/safe_mode/mod.rs`.
  - The Network capability dropped: `caps`, [`src/kernel_core/process_spawn/capsule_spawn/runner/profile_refuse.rs:24-31`](../../src/kernel_core/process_spawn/capsule_spawn/runner/profile_refuse.rs#L24-L31 "NOT_SAFE").
  - The `[PROFILE]` log line: `check`, [`src/kernel_core/process_spawn/capsule_spawn/runner/profile_gate.rs:32-48`](../../src/kernel_core/process_spawn/capsule_spawn/runner/profile_gate.rs#L32-L48 "check").
  - Apps kept off by mode: `withheld`, [`src/userspace/init/app_choice/profile.rs:36-43`](../../src/userspace/init/app_choice/profile.rs#L36-L43 "withheld").
  - Recovery skips setup and opens a Terminal: `skips_setup`, [`src/userspace/init/spawn_plan/wizard_plan.rs:30-51`](../../src/userspace/init/spawn_plan/wizard_plan.rs#L30-L51 "skips_setup").
  - Install boots the Standard kernel: `BootIntent`, [`nonos-bootloader/src/menu/types/intent.rs:27-39`](../../nonos-bootloader/src/menu/types/intent.rs#L27-L39 "BootIntent"), and `resolve_action`, [`nonos-bootloader/src/entry/action.rs:22-45`](../../nonos-bootloader/src/entry/action.rs#L22-L45 "resolve_action").
  - Bit 11: `INSTALL_REQUESTED` and `handoff_flag`, [`nonos-bootloader/src/handoff/types/install.rs:72-76`](../../nonos-bootloader/src/handoff/types/install.rs#L72-L76 "handoff_flag").
  - On an install boot setup starts on Install: `install_boot` and `mode_sel`, [`userland/capsule_setup_wizard/src/state.rs:85-105`](../../userland/capsule_setup_wizard/src/state.rs#L85-L105 "mode_sel").
- How the kernel learns the mode
  - The mode bits: `PROFILE_RECOVERY`, [`src/boot/handoff/types/constants.rs:58-61`](../../src/boot/handoff/types/constants.rs#L58-L61 "PROFILE_RECOVERY").
  - The reading order and the no-handoff default: `boot_profile`, [`src/boot/handoff/api/profile.rs:60-75`](../../src/boot/handoff/api/profile.rs#L60-L75 "boot_profile").
  - The process stat header: `BOOT_PROFILE_HARDENED`, [`src/syscall/microkernel/procstat_header.rs:68-71`](../../src/syscall/microkernel/procstat_header.rs#L68-L71 "BOOT_PROFILE_HARDENED").
  - The splash of the Terminal: `os_line`, [`userland/capsule_terminal/src/paint/fetch_boot.rs:17-35`](../../userland/capsule_terminal/src/paint/fetch_boot.rs#L17-L35 "os_line").
- Development boots
  - The development loader on the `dev` profile and its twins: `loader`, [`tools/nix/config.nix:115-120`](../../tools/nix/config.nix#L115-L120 "loader"), [`tools/nix/config.nix:139`](../../tools/nix/config.nix#L139 "loader").
  - Looking for F12: `check_dev_key_held`, [`nonos-bootloader/src/menu/dev_check.rs:20-41`](../../nonos-bootloader/src/menu/dev_check.rs#L20-L41 "check_dev_key_held").
  - The F12 override and its description: `dev_override`, [`nonos-bootloader/src/entry/dev.rs:23-38`](../../nonos-bootloader/src/entry/dev.rs#L23-L38 "dev_override"), and `description`, [`nonos-bootloader/src/menu/types/mode.rs:41-44`](../../nonos-bootloader/src/menu/types/mode.rs#L41-L44 "description").
  - A Development boot past the floor: `Floor::Held`, [`nonos-bootloader/src/menu/types/mode.rs:41-51`](../../nonos-bootloader/src/menu/types/mode.rs#L41-L51 "description").
  - The release seal: `args.release`, [`tools/nonos_seal/__main__.py:49-50`](../../tools/nonos_seal/__main__.py#L49-L50 "release").

## The loader entry handlers

### `resolve_action` (`nonos-bootloader/src/entry/action.rs`)

On an Install action the mode resolves to Standard, never less: enforcement raises it to the build floor, and the kernel is verified and attested exactly as a Standard boot.

### `install_source` (`nonos-bootloader/src/entry/install_source.rs`)

The two regions the installer writes to a disk, and the partition the loader came from, recorded for the kernel.

The loader is recorded as the file the firmware read, not the image it built from that file: what sits at the base of LoadedImage is the PE after section placement and relocation, a megabyte larger than BOOTX64.EFI and not a bootable file. So the file is read again here, from the volume this loader came from, into loader memory the kernel never reclaims. The kernel image is the buffer that was read and verified above. A loader whose file cannot be found records a zero region, and the installer then says so instead of writing a disk with no bootloader on it.

`boot_media` is leaked into loader memory like the loader file, so it outlives boot services; a zero region when the firmware named no partition.

`boot_disk` reads the package store here for a kernel whose own disk drivers may not reach the disk it lies on, and from the same disk the model files of the live plan; a zero region for either the disk does not carry.

### `secure_boot_enabled` (`nonos-bootloader/src/entry/dev.rs`)

The SecureBoot global variable is a single byte; uefi 0.23 writes it into a caller-provided buffer and returns the filled slice with its attributes.

## See also

- [Boot modes](boot-modes.md)
- [What each entry changes](boot-modes-entries.md)
