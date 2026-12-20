# Requirements: where this comes from

The code behind [Requirements](requirements.md), section by section.

## The sources

- Processor and firmware
  - One loader and the kernel on the ESP: `esp` in [`tools/nonos_seal/media.py:59-65`](../../tools/nonos_seal/media.py#L59-L65 "esp").
  - The NX and physical address refusals: `verify_hardware_requirements` in [`nonos-bootloader/src/boot/security/hardware.rs:27-35`](../../nonos-bootloader/src/boot/security/hardware.rs#L27-L35 "verify_hardware_requirements").
  - `HARDWARE RNG` listed as missing: `missing` in [`nonos-bootloader/src/bootmenu/ready.rs:55-62`](../../nonos-bootloader/src/bootmenu/ready.rs#L55-L62 "missing").
  - The advice on RDRAND, the TPM and virtio-rng: `PLATFORM` in [`nonos-bootloader/src/display/boot/refusal/platform.rs:21-36`](../../nonos-bootloader/src/display/boot/refusal/platform.rs#L21-L36 "PLATFORM").
- Secure Boot and the TPM
  - The menu raises the floor of the build and never lowers it: `policy_of` in [`nonos-bootloader/src/bootmenu/ready.rs:43-52`](../../nonos-bootloader/src/bootmenu/ready.rs#L43-L52 "policy_of").
  - `hardened` and `airgapped` use the production loader policy: `loader` in [`tools/nix/config.nix:115-128`](../../tools/nix/config.nix#L115-L128 "loader").
  - `BUILD FLOOR` beside the Secure Boot and TPM state: `facts` in [`nonos-bootloader/src/bootmenu/platform.rs:33-50`](../../nonos-bootloader/src/bootmenu/platform.rs#L33-L50 "facts").
  - The loader signed with the db key alone, and the `--release` stop: `secure_boot` in [`tools/nonos_seal/chain.py:97-104`](../../tools/nonos_seal/chain.py#L97-L104 "secure_boot") and [`tools/nonos_seal/__main__.py:91`](../../tools/nonos_seal/__main__.py#L91 "kernel_bin").
  - `ROLLBACK` with `NO COUNTER`: `tpm_counter_ok` in [`nonos-bootloader/src/bootmenu/platform.rs:46-50`](../../nonos-bootloader/src/bootmenu/platform.rs#L46-L50 "tpm_counter_ok").
  - No floor without a TPM, and its note: `Floor::Unprotected` in [`nonos-bootloader/src/boot/crypto/rollback/floor.rs:63-69`](../../nonos-bootloader/src/boot/crypto/rollback/floor.rs#L63-L69 "Unprotected").
  - The loader word only: `decide` in [`src/security/boot/loader_check/run.rs:34-55`](../../src/security/boot/loader_check/run.rs#L34-L55 "decide"), and its log line, `SelfReported` in [`src/security/boot/loader_check/log.rs:30-31`](../../src/security/boot/loader_check/log.rs#L30-L31 "SelfReported").
  - The data volume key from the TPM: `derive_for_kernel` in [`src/security/tpm/machine_key/kernel_label.rs:37-41`](../../src/security/tpm/machine_key/kernel_label.rs#L37-L41 "derive_for_kernel").
  - Wi-Fi passphrases sealed with ChaCha20-Poly1305: `seal_file` in [`userland/nonos_wifi_client/src/saved/file.rs:29-52`](../../userland/nonos_wifi_client/src/saved/file.rs#L29-L52 "seal_file").
  - The sealing key from the TPM: `with_key` in [`userland/nonos_wifi_client/src/saved/key.rs:21-25`](../../userland/nonos_wifi_client/src/saved/key.rs#L21-L25 "with_key"), and its refusal, `NoTpm` in [`userland/nonos_wifi_client/src/saved/error.rs:44`](../../userland/nonos_wifi_client/src/saved/error.rs#L44 "NoTpm").
- Memory
  - No minimum beyond NX and the address width: `verify_hardware_requirements` in [`nonos-bootloader/src/boot/security/hardware.rs:27-35`](../../nonos-bootloader/src/boot/security/hardware.rs#L27-L35 "verify_hardware_requirements").
  - 256 MiB free for a volume in RAM, and the `[DATA] live boot:` line: `LEAST` in [`src/fs/blockfs_volume/session.rs:37-47`](../../src/fs/blockfs_volume/session.rs#L37-L47 "LEAST").
  - The system share, the larger of 1 GiB and a quarter: `reserve` in [`src/fs/cryptoblock/ram.rs:58-61`](../../src/fs/cryptoblock/ram.rs#L58-L61 "reserve").
  - The Qwen install refusal: `WHY_NO_MEMORY` in [`userland/market_proto/src/reason/volume.rs:54-58`](../../userland/market_proto/src/reason/volume.rs#L54-L58 "WHY_NO_MEMORY").
  - 8G by default, and the help on 2G: `mem` in [`tools/nonos_qemu/__main__.py:64`](../../tools/nonos_qemu/__main__.py#L64 "args").
- USB stick
  - 384 MiB for the table, store, plan and ESP: `USB_MB` in [`tools/nonos_seal/media.py:30`](../../tools/nonos_seal/media.py#L30 "USB_MB").
  - The Qwen3 0.6B tier laid past the ESP: `STICK_TIER` in [`tools/nonos_seal/media.py:36`](../../tools/nonos_seal/media.py#L36 "STICK_TIER").
  - 1 MiB kept for the backup table: `GPT_TAIL` in [`tools/nonos_seal/media.py:39`](../../tools/nonos_seal/media.py#L39 "GPT_TAIL").
  - The size of the model file: `QWEN3` in [`userland/capsule_linux/src/linux/file/models/pinned_qwen3.rs:29-33`](../../userland/capsule_linux/src/linux/file/models/pinned_qwen3.rs#L29-L33 "QWEN3").
- A disk to install to
  - The drivers the installer asks: `ALL` in `userland/nonos_blk_client/src/driver/table.rs`.
  - The capsules an image carries: `shipped` in [`tools/nix/image.nix:64-67`](../../tools/nix/image.nix#L64-L67 "shipped"), every capsule of `tools/nix/capsules.json` whose feature the kernel enables; `microkernel-full-gui` in `Cargo.toml`, which the `standard` profile builds, enables `nonos-capsule-driver-sdhci` and `nonos-capsule-driver-ufs`.
  - 2177 MiB: `MIN_DISK_SECTORS` in [`userland/nonos_disk/src/layout/sizes.rs:38`](../../userland/nonos_disk/src/layout/sizes.rs#L38 "MIN_DISK_SECTORS").
  - 4096-byte blocks refused: `refusal` in [`userland/nonos_blk_client/src/disks/describe.rs:50-58`](../../userland/nonos_blk_client/src/disks/describe.rs#L50-L58 "refusal").
  - RST in RAID mode taken by the SATA driver: `is_ahci_function` in [`userland/capsule_driver_ahci/src/discover/rule.rs:49-58`](../../userland/capsule_driver_ahci/src/discover/rule.rs#L49-L58 "is_ahci_function").
  - The installer word on RST or VMD: `raid_hides_disks` in [`userland/nonos_blk_client/src/disks/survey_count.rs:31-37`](../../userland/nonos_blk_client/src/disks/survey_count.rs#L31-L37 "raid_hides_disks").
- Network
  - The two Wi-Fi drivers: `SERVICES` in [`userland/nonos_wifi_client/src/driver/services.rs:34-36`](../../userland/nonos_wifi_client/src/driver/services.rs#L34-L36 "SERVICES").
  - PCI ids 10ec:b821 and 10ec:c821: `RTL8821CE_DEVICE_IDS` in `userland/capsule_driver_rtl8821ce/src/constants/pci.rs`.
  - `card not supported yet`: `NoAirPath` in [`userland/nonos_wifi_client/src/driver/stage_kind.rs:66`](../../userland/nonos_wifi_client/src/driver/stage_kind.rs#L66 "NoAirPath").
  - The wired drivers, used once a cable is in: `WIRED` in `userland/capsule_setup_wizard/src/network/wired.rs:3-14`.

## See also

- [Requirements](requirements.md)
