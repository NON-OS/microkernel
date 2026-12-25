# Features: what the default image carries

The features the default image carries, the drivers this change adds, what was taken back out, the ACPI capsule, and a capsule not yet sealed; part of [Features](feature-inventory.md).

## What the default image carries

`microkernel-full-gui` ([`Cargo.toml:1295`](../../Cargo.toml#L1295 "microkernel-full-gui")) is the desktop and every real program and driver:

- the desktop: the compositor, window manager, shell, login, settings, the apps, the terminal, the Linux personality, the browser, the wallet and the market;
- the network stack and both anonymity networks: `net.core`, `net.sockets`, Nym (`net.nym`, `net.socks5`) and Tor (`net.anon`);
- the NOX settle and proof fetch services: `nonos-capsule-nox-settle`, `nonos-capsule-prove-fetch`;
- first-boot setup and the installer;
- every production hardware driver:
  - NICs: virtio, e1000, e1000e, igb, rtl8139, rtl8169, pcnet, vmxnet3, tulip, iwlwifi, rtl8821ce, rtl8822ce, rtl8852be and mt7921;
    and the ASIX AX88179 and Realtek RTL8153 USB adapters, host-proved, not booted (QEMU has neither), both outside the Standard profile;
  - storage: virtio-blk, virtio-scsi, NVMe, AHCI, PIIX IDE, pvscsi, MPT, SDHCI, UFS and USB mass
    storage, and BusLogic, host-proved, not booted (QEMU has no BusLogic device);
  - USB host controllers: xHCI, EHCI, OHCI and UHCI, and USB hubs;
  - input: PS/2, virtio-input, USB HID and I2C HID, and Bluetooth LE keyboards and mice over a USB
    controller (`driver-bt-usb`, with the RTL8821C patch it loads), host-proved, not yet booted on hardware;
  - display: virtio-gpu and VMware SVGA;
  - audio: HDA, AC'97 and USB audio;
  - USB cameras (UVC), smart cards (CCID) and FIDO security keys;
  - the I2C bus;
  - VirtualBox and Hyper-V guest support.

`standard` takes `capsule-serial-debug` out of that set, so no capsule writes to the serial console (`drop`, [tools/nix/config.nix](../../tools/nix/config.nix#L116 "drop")). The `hardened` and `airgapped` profiles start from the same set and take out the same feature, and `airgapped` also takes out every network feature (`networkFeatures`, [tools/nix/config.nix](../../tools/nix/config.nix#L50 "networkFeatures")). Both take out Bluetooth, a radio (`radioFeatures`, [radioFeatures](../../tools/nix/config.nix#L72 "radioFeatures")).

## The drivers this change adds, and what booted

The rule of the project: a driver QEMU can exercise goes in once a boot shows it working, and a driver QEMU cannot exercise goes in only if it stays idle when it finds no device. Each lane below booted the throwaway-key `standard-dev` image (lanes A to C: sha256 `e1b3cff8…`; lane E: `2f423b3b…`, with the OHCI fix) under QEMU q35 with VT-d (`iommu=intel`), TCG, for 25 minutes, with the egress capture on (`scripts/no_telemetry_qemu_capture.sh`, `NONOS_QEMU_LANES`). A `standard` image prints nothing from its capsules, so "up" means spawned, its device confined to its own IOMMU domain where it has one, and no exit for the whole run. It does not mean a transfer was seen, except where the capture shows one.

| driver | lane | what the boot showed | level |
|---|---|---|---|
| e1000e | A: `nic=e1000e ehci ufs usb-audio` | carried every frame of the boot: 2313 frames, egress PASS, MAC `02:75:03:de:83:9a` | booted, working |
| igb | B: `nic=igb uhci ohci` | carried every frame: 2307 frames, egress PASS, MAC `32:c8:c4:83:14:a0` | booted, working |
| ehci | A | up, with the USB stick of the lane behind it | booted, up |
| uhci | C: `uhci` | up beside AHCI, with no refusal in the run (egress PASS, 2278 frames), on a tree before the port-only rule; under the port-only rule its Command write was refused until the fix that follows, then booted on: `8086:7020 started, serving driver.uhci0` | booted, up |
| | A | as the companion of the EHCI, refused: `00:1d.7 reaches it through 00:1d.0 without ACS; driver.ehci0 holds it`, then status 6. The group is not split across capsules (the port-only rule), so this is the rule working | booted, refused as designed |
| ohci | E: `nic=usb-net bochs-display usb-ccid ohci` | up, with AHCI up beside it and no refusal in the run | booted, up |
| | B, before the fix | status 6: it asked for its 256-byte BAR rounded up to a page, which the broker refuses as past the BAR (`[MMIO] err` EINVAL). Its retries took AHCI down with it. Fixed in the driver ([register_grant](../../userland/capsule_driver_ohci/src/facts/pci.rs#L32 "register_grant")); EHCI had the same rounding, which the 4 KiB QEMU BAR hid and an Intel 1 KiB BAR would not. `ohci_proofs` and `ehci_proofs` check the grant against the window rule of the broker itself, and the old rounding is caught | host-tested |
| ufs | A | up, its UFS device present | booted, up |
| usb-hub, usb-audio | A, B | up | booted, up |
| ccid | E | up with a card reader present (`usb-ccid`, no card) | booted, up |
| uvc, fido | every lane | up and idle with no device; QEMU has no UVC camera, and a FIDO key needs one from the host | booted, idle |
| prove-fetch | every lane | up; it sent no frame the capture failed | booted, up |
| nox-settle | none | not reached: the boot of every lane waits at first-boot setup (`app.setup_wizard`), and nox-settle comes up with the desktop services after it ([`src/userspace/init/spawn_plan/desktop_services.rs:32`](../../src/userspace/init/spawn_plan/desktop_services.rs#L32 "nox_settle")) | host-tested |

## Taken back out, after the lanes

These were in the first draft of this change and are out of the default image again. Each is listed under "Real, but held back" with what would let it ship.

- ixgbe, igc, cdc-ncm, cdc-acm and usb-mic: QEMU has no device for them (no 82599 or I225, no NCM function, its `usb-serial` is FTDI, its `usb-audio` plays only), so no lane can show them working.
- cdc-ecm and rndis: lane E put the QEMU `usb-net` in place of the NIC, and the capture held no frame from the guest (`EMPTY`), so neither carried traffic. The net.core calls to both went unanswered (`[DIAG] ipc.call unanswered driver.rndis0`, `driver.cdc_ecm0`, ETIMEDOUT).
- bga: lane E, status 6. Its framebuffer map asks for write-combining (`MK_MMIO_MAP_WC`, L17), and the broker of that tree knew no MMIO flag (`FLAGS_KNOWN = 0`), so it answered EOPNOTSUPP. The broker now knows `MAP_WC` ([cache.rs](../../src/hardware/broker/mmio/cache.rs#L25 "FLAGS_KNOWN")).

## The ACPI capsule, power only

`nonos-capsule-acpi` is in `microkernel-full-gui`, so Standard, Hardened and Air-Gapped carry it. It is built with `release-power-only` ([Capsule.mk](../../userland/capsule_acpi/Capsule.mk#L24 "release-power-only")), which keeps what the battery, AC, lid and buttons need and the backlight, and leaves out every other part that acts on the machine ([rule.rs](../../userland/capsule_acpi/src/release/rule.rs#L50 "SHIPPED"), proved in `capsule_acpi_proofs`; the capsule README, "Release build", gives each reason). Hardened and Air-Gapped keep it: it reaches no network, claims no PCI function and does no DMA, and its tables are measured into the attestation registry.

- Runs: the backlight (`_BCM`, the brightness keys, SET_BRIGHTNESS from the desktop shell); the tables loaded, the EC found, the regions connected with their _REG, `_INI`, ACPI mode with the runtime GPEs and the SCI, the GPE and _Qxx of the EC, batteries and AC adapters (`_STA`, `_BIX`/`_BIF`, `_BST`, `_PSR`) reported through `MkAcpiPower`, lids and control-method buttons, and what only reads (inventory, `_PRT`, SMBIOS, serial and legacy devices, proximity, the PCI `_DSM` facts, hotkey names).
- Left out: `\_PIC(1)`, every `_OSC`, `\_S5` to the kernel and the PREPARE_SLEEP `\_TTS`/`\_PTS`, the reserved ranges, hidden functions' `_PS0`, hot plug, platform device records, `_BTP`, the wiped power-off of the capsule itself, the hand-over of the fixed power button, cooling, processor records, hardware-error acknowledgement, port facts, Type-C, device power with runtime wake, and the ops that act (PREPARE_SLEEP, DEVICE_POWER, GPIO_EVENT, SET_POWER_CAP answer EPERM). Hot plug and runtime wake are said to be off in this release at start, and again when firmware or a driver asks for them.
- A power-button press reaching the capsule (a PNP0C0C Notify) goes to the desktop as its Power key; the fixed button stays with the kernel poll. A critical battery is reported, and the watch of the kernel itself (ask the desktop, then power off 30 s later) acts on it.
- MkBatteryStatus form 1 hands the bar and About the whole word of the report, so they say "57% Charging". The word carries the minutes left as well when one battery alone is charging or discharging and its firmware gives a rate (bits 16-31 under bit 13, [`src/hardware/broker/acpi/power_report.rs:42`](../../src/hardware/broker/acpi/power_report.rs#L42 "KNOWN_BITS")), so the bar's tooltip says "about 1 hour 40 minutes left" or "full in about 40 minutes", rounded, and "time left unknown" otherwise.

Still open from before: a `Firmware` capability bit in place of Admin, and the seal.

## A capsule that is in the image but not yet sealed

The kernel embeds each capsule certificate, manifest and attestation trailer from `nonos-data/trust/capsules/`. The release seal writes those files with the release keys, and the maintainers commit them. `nix build` refuses a kernel that ships a capsule with no trust set (`unsealed`, [`tools/nix/image.nix:179`](../../tools/nix/image.nix#L179 "unsealed")). That gate applies before and after this change:

- On 2026-10-24, before this change, 15 capsules that the default image already carried had no trust set: pcnet, vmxnet3, tulip, virtio-input, vmware-svga, ac97, vmmdev, vmmouse, vmbus, piix-ide, virtio-scsi, pvscsi, buslogic, mpt and sdhci. Host-tested: the condition of the gate itself, run over `tools/nix/capsules.json`.
- The 13 capsules this change adds have no trust set either: the 11 drivers, plus nox-settle and prove-fetch.
- `driver-ixgbe`, `driver-cdc-ecm`, `driver-cdc-ncm`, `driver-rndis`, `driver-smbus` and `driver-bga` are in the profile, and `driver-ccid`, `driver-fido` and `driver-uvc` are out of it (no client in this release can use them; their reasons are in docs/hardware/MATRIX.md).
- `driver-igc` (Intel I225 and I226, the 2.5 GbE of most mini PCs and many boards since 2020) is in `microkernel-full-gui`; it has no trust set either.
- `driver-rtl8822ce` (Realtek RTL8822CE, 10ec:c822 and 10ec:c82f, a 2x2 Wi-Fi 5 card in many laptops since 2019) is in `microkernel-full-gui`; it has no trust set either. Its PHY tables are those of rtw88, taken under the BSD-3-Clause option of that code (userland/capsule_driver_rtl8822ce/README.md).
- `driver-mt7921` (MediaTek MT7921 and MT7922 Wi-Fi: AMD RZ608 and RZ616, the ThinkPad T14 Gen 4 AMD among many) is in `microkernel-full-gui`; it has no trust set either. Its card firmware is not in the image: the loader reads the pinned package from the boot medium (`scripts/firmware_package.py`).
- `driver-rtl8852be` (Realtek RTL8852BE, 10ec:b852 and 10ec:b85b, a 2x2 Wi-Fi 6 card in many laptops since 2021, run as a 20 MHz legacy station) is in `microkernel-full-gui`; it has no trust set either. Its register tables are those of rtw89, taken under the BSD-3-Clause option of that code (userland/capsule_driver_rtl8852be/docs/licence.md).
- `acpi` (capsule_acpi, built with its `release-power-only` feature) is in `microkernel-full-gui`, so the bar reads the battery; it has no trust set either. What that build runs and leaves out is below, under "The ACPI capsule, power only".
- `driver-bt-usb` (the Bluetooth LE host over USB, for keyboards and mice; on the RTL8821CE combo card it first loads the Realtek RTL8821C patch from linux-firmware, embedded under its redistribution licence: userland/capsule_driver_bt_usb/firmware/README.md) is in `microkernel-full-gui`; it has no trust set either. `hardened` and `airgapped` take it out.
- `driver-ax88179` (ASIX AX88179, AX88178A) is built by its own `microkernel-driver-ax88179` profile and is not in `microkernel-full-gui`: its register programming was read from Linux, and the project has yet to decide whether that may ship.
- `driver-rtl8153` (Realtek RTL8153, RTL8153B) likewise: its own `microkernel-driver-rtl8153` profile, not in `microkernel-full-gui`, until the project decides whether Linux-derived register programming may ship.
- `nsh-attest` and `nsh-front` are release capsules, shipped by the `standard` and `server` profiles (`nonos-server`); the 0.9.3.5 seal wrote their trust sets. nsh.front compiles no identity in: the machine makes its host keys at its first boot, nsh.attest seals them to its TPM, and the enrolment, role table and revocation list are the records of the machine itself (docs/nsh/nsh-server-runbook.md).
- The seal wrote `driver-vmware-svga`, `driver-vmxnet3`, `nox-settle` and `prove-fetch`, and they left the baseline.
- `user-files` is in `microkernel-full-gui`; it has no trust set either, and its publisher keys are made at the release seal.
- The 0.9.3.5 seal wrote the trust sets of all 34, and they left the baseline.
- A trust set that exists can still be stale. `nix build` also refuses a kernel when the sealed manifest of a shipped capsule grants other caps than its `Capsule.mk` now says (`scripts/check_sealed_caps.py`, called from [tools/nix/image.nix](../../tools/nix/image.nix#L17 "check_sealed_caps")). On 2026-10-24, nine sealed manifests were stale this way. Five follow from the narrowing of this change: keyring, login, payment, wallet-nonos and virtio-gpu. Four come from changes on main since the last seal: input-router, linux, boot-splash and i2c-pci. The next seal rewrites all nine. Host-tested: the `--self-test` of the script, run by the flake `static-abi` check.

Two registry tools in the release profiles, CPython and the libc-test suite, have no trust set and wait on the next seal. A development image (`make dev-image`, `tools/nonos-dev-image`) is sealed with throwaway keys and builds and boots now.

The unsealed list, as `scripts/baselines/unsealed.txt` holds it ([unsealed.txt](../../scripts/baselines/unsealed.txt#L4 "cpython")). The flake `static-release-trust` check ([`tools/nix/checks.nix:467`](../../tools/nix/checks.nix#L467 "static-release-trust")) fails when a release profile ships any other capsule without its trust set, when one of these is sealed and still listed, or when this list and the baseline differ:

<!-- unsealed: begin -->
- `cpython`
- `libc-test`
<!-- unsealed: end -->
