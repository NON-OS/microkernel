# Standard image inventory (generated at 551bbd3470)

Profile `standard` = kernel features `microkernel-full-gui` + `nonos-server`, minus `capsule-serial-debug` (tools/nix/config.nix). 109 components: the kernel, the loader and 107 capsules. LOC counts non-blank, non-comment Rust lines in the crate of the component itself. "unsafe" counts `unsafe {`, `unsafe fn`, `unsafe impl`, `unsafe extern` sites. "no SAFETY" is a heuristic upper bound: the number of sites with no SAFETY/Safety comment in the 6 lines above them, so a file-level anchor is not seen. Caps are the manifest ceiling from tools/nix/capsules.json; "unproven" lists the bits scripts/cap_audit.py finds no evidence for (status `no evidence`). C code is not in the LOC column: see the note below.

| component | dir | LOC | unsafe | no SAFETY | path-dep LOC | caps ceiling | unproven caps |
|---|---|---:|---:|---:|---:|---|---|
| bootloader | `nonos-bootloader` | 25344 | 194 | 113 |  |  |  |
| kernel | `src` | 212062 | 2062 | 803 |  |  |  |
| about | `userland/capsule_about` | 4233 | 3 | 1 | 20637 | CoreExec IPC Memory Debug GraphicsDisplayQuery GraphicsSurfaceCreate AttestRead |  |
| acpi | `userland/capsule_acpi` | 7703 | 6 | 0 | 15854 | IPC Memory Debug DeviceEnum Driver Irq AcpiOwner PowerControl |  |
| app_store | `userland/capsule_app_store` | 3640 | 1 | 0 | 27848 | CoreExec IPC Memory Debug GraphicsDisplayQuery GraphicsSurfaceCreate AppInstall |  |
| attest | `userland/capsule_attest` | 526 | 3 | 1 | 4130 | CoreExec IPC Memory AttestRead | CoreExec |
| audio | `userland/capsule_audio` | 1189 | 1 | 0 | 3916 | IPC Memory Debug |  |
| audio_player | `userland/capsule_audio_player` | 6883 | 5 | 5 | 25982 | CoreExec Network IPC Memory Crypto FileSystem Debug GraphicsDisplayQuery GraphicsSurfaceCreate |  |
| boot-splash | `userland/capsule_boot_splash` | 714 | 5 | 2 | 13011 | IPC Memory Debug GraphicsSurfaceCreate |  |
| browser | `userland/capsule_browser` | 47352 | 59 | 51 | 27855 | CoreExec Network IPC Memory Crypto Debug GraphicsDisplayQuery GraphicsSurfaceCreate |  |
| calculator | `userland/capsule_calculator` | 2954 | 1 | 0 | 18253 | CoreExec IPC Memory Debug GraphicsDisplayQuery GraphicsSurfaceCreate |  |
| clipboard | `userland/capsule_clipboard` | 402 | 1 | 0 | 3717 | IPC Memory |  |
| compositor | `userland/compositor` | 7577 | 22 | 3 | 6200 | IPC Memory Debug GraphicsDisplayQuery GraphicsSurfaceCreate GraphicsSurfaceMap GraphicsPresent |  |
| crypto | `userland/capsule_crypto` | 847 | 2 | 2 | 3717 | IPC Memory |  |
| desktop-shell | `userland/capsule_desktop_shell` | 13006 | 14 | 4 | 20232 | CoreExec Network IPC Memory FileSystem Debug GraphicsSurfaceCreate SpawnWindow Keyring |  |
| driver-ac97 | `userland/capsule_driver_ac97` | 829 | 4 | 0 | 3717 | IPC Memory Debug DeviceEnum Driver Dma Pio |  |
| driver-ahci | `userland/capsule_driver_ahci` | 2855 | 37 | 1 | 3717 | IPC Memory Debug DeviceEnum Driver Mmio Irq Dma |  |
| driver-bga | `userland/capsule_driver_bga` | 723 | 24 | 0 | 6481 | IPC Memory Debug GraphicsSurfaceCreate DeviceEnum Driver Mmio |  |
| driver-bt-usb | `userland/capsule_driver_bt_usb` | 3276 | 1 | 0 | 14682 | IPC Memory Crypto Debug DeviceEnum InputSource Keyring |  |
| driver-buslogic | `userland/capsule_driver_buslogic` | 498 | 6 | 0 | 5305 | CoreExec IPC Memory Debug DeviceEnum Driver Dma Pio | CoreExec |
| driver-cdc-ecm | `userland/capsule_driver_cdc_ecm` | 367 | 1 | 0 | 5473 | IPC Memory Debug |  |
| driver-cdc-ncm | `userland/capsule_driver_cdc_ncm` | 591 | 1 | 0 | 5473 | IPC Memory Debug |  |
| driver-e1000 | `userland/capsule_driver_e1000` | 1184 | 33 | 6 | 3960 | IPC Memory Debug DeviceEnum Driver Mmio Dma |  |
| driver-e1000e | `userland/capsule_driver_e1000e` | 2186 | 74 | 1 | 3960 | IPC Memory Debug DeviceEnum Driver Mmio Dma |  |
| driver-ehci | `userland/capsule_driver_ehci` | 2081 | 9 | 0 | 3874 | IPC Memory Debug DeviceEnum Driver Mmio Dma |  |
| driver-hda | `userland/capsule_driver_hda` | 4093 | 78 | 1 | 3717 | IPC Memory Debug DeviceEnum Driver Mmio Irq Dma |  |
| driver-i2c-hid | `userland/capsule_driver_i2c_hid` | 2650 | 0 | 0 | 3717 | IPC Memory Debug InputSource |  |
| driver-i2c-pci | `userland/capsule_driver_i2c_pci` | 2030 | 5 | 0 | 3717 | IPC Memory Debug DeviceEnum Driver Mmio |  |
| driver-igb | `userland/capsule_driver_igb` | 1798 | 51 | 25 | 3960 | IPC Memory Debug DeviceEnum Driver Mmio Dma |  |
| driver-igc | `userland/capsule_driver_igc` | 1665 | 53 | 19 | 3960 | IPC Memory Debug DeviceEnum Driver Mmio Dma |  |
| driver-iwlwifi | `userland/capsule_driver_iwlwifi` | 7855 | 8 | 1 | 13820 | IPC Memory Debug DeviceEnum Driver Mmio Irq Dma |  |
| driver-ixgbe | `userland/capsule_driver_ixgbe` | 1460 | 46 | 17 | 3960 | IPC Memory Debug DeviceEnum Driver Mmio Dma |  |
| driver-mpt | `userland/capsule_driver_mpt` | 655 | 10 | 0 | 5305 | CoreExec IPC Memory Debug DeviceEnum Driver Mmio Dma | CoreExec |
| driver-mt7921 | `userland/capsule_driver_mt7921` | 3288 | 10 | 1 | 13820 | IPC Memory Debug DeviceEnum Driver Mmio Dma |  |
| driver-nvme | `userland/capsule_driver_nvme` | 3881 | 40 | 1 | 3717 | IPC Memory Debug DeviceEnum Driver Mmio Irq Dma |  |
| driver-ohci | `userland/capsule_driver_ohci` | 1860 | 9 | 0 | 3874 | IPC Memory Debug DeviceEnum Driver Mmio Dma |  |
| driver-pcnet | `userland/capsule_driver_pcnet` | 1033 | 25 | 12 | 3960 | IPC Memory Debug DeviceEnum Driver Mmio Dma |  |
| driver-piix-ide | `userland/capsule_driver_piix_ide` | 1220 | 3 | 0 | 3717 | CoreExec IPC Memory Debug DeviceEnum Driver Dma Pio | CoreExec |
| driver-ps2-input | `userland/capsule_driver_ps2_input` | 1895 | 1 | 1 | 5646 | IPC Memory Debug DeviceEnum Driver Irq Pio InputSource |  |
| driver-pvscsi | `userland/capsule_driver_pvscsi` | 448 | 12 | 0 | 5305 | CoreExec IPC Memory Debug DeviceEnum Driver Mmio Dma | CoreExec |
| driver-rndis | `userland/capsule_driver_rndis` | 508 | 1 | 0 | 5473 | IPC Memory Debug |  |
| driver-rtl8139 | `userland/capsule_driver_rtl8139` | 1068 | 3 | 1 | 3960 | IPC Memory Debug DeviceEnum Driver Dma Pio |  |
| driver-rtl8169 | `userland/capsule_driver_rtl8169` | 2150 | 68 | 2 | 3960 | IPC Memory Debug DeviceEnum Driver Mmio Dma |  |
| driver-rtl8821ce | `userland/capsule_driver_rtl8821ce` | 6882 | 13 | 5 | 13820 | IPC Memory Debug DeviceEnum Driver Mmio Dma |  |
| driver-rtl8822ce | `userland/capsule_driver_rtl8822ce` | 12040 | 1 | 0 | 13820 | IPC Memory Debug DeviceEnum Driver Mmio Dma |  |
| driver-rtl8852be | `userland/capsule_driver_rtl8852be` | 5906 | 11 | 7 | 13820 | IPC Memory Debug DeviceEnum Driver Mmio Dma |  |
| driver-sdhci | `userland/capsule_driver_sdhci` | 4039 | 11 | 1 | 3849 | IPC Memory Debug DeviceEnum Driver Mmio Dma |  |
| driver-smbus | `userland/capsule_driver_smbus` | 672 | 1 | 0 | 3717 | IPC Memory Debug DeviceEnum Driver Pio |  |
| driver-tulip | `userland/capsule_driver_tulip` | 1027 | 21 | 10 | 3960 | IPC Memory Debug DeviceEnum Driver Mmio Dma |  |
| driver-ufs | `userland/capsule_driver_ufs` | 1548 | 5 | 3 | 3849 | IPC Memory Debug DeviceEnum Driver Mmio Dma |  |
| driver-uhci | `userland/capsule_driver_uhci` | 2039 | 6 | 0 | 3874 | IPC Memory Debug DeviceEnum Driver Dma Pio |  |
| driver-usb-audio | `userland/capsule_driver_usb_audio` | 826 | 1 | 0 | 5473 | IPC Memory Debug |  |
| driver-usb-hid | `userland/capsule_driver_usb_hid` | 3078 | 1 | 0 | 5646 | IPC Memory Debug InputSource |  |
| driver-usb-hub | `userland/capsule_driver_usb_hub` | 245 | 1 | 0 | 4638 | IPC Memory Debug |  |
| driver-usb-msc | `userland/capsule_driver_usb_msc` | 3018 | 1 | 0 | 3979 | CoreExec IPC Memory | CoreExec |
| driver-virtio-blk | `userland/capsule_driver_virtio_blk` | 1763 | 4 | 0 | 4680 | CoreExec IPC Memory Debug DeviceEnum Driver Mmio Irq Dma Pio | CoreExec |
| driver-virtio-gpu | `userland/capsule_driver_virtio_gpu` | 2839 | 6 | 0 | 7444 | IPC Memory Debug GraphicsSurfaceCreate DeviceEnum Driver Mmio Dma |  |
| driver-virtio-input | `userland/capsule_driver_virtio_input` | 1011 | 9 | 6 | 6609 | IPC Memory Debug DeviceEnum Driver Mmio Dma InputSource |  |
| driver-virtio-net | `userland/capsule_driver_virtio_net` | 1688 | 5 | 0 | 4923 | IPC Memory Debug DeviceEnum Driver Mmio Dma Pio |  |
| driver-virtio-rng | `userland/capsule_driver_virtio_rng` | 997 | 5 | 0 | 4680 | IPC Memory Debug DeviceEnum Driver Mmio Dma Pio |  |
| driver-virtio-scsi | `userland/capsule_driver_virtio_scsi` | 530 | 9 | 6 | 6268 | CoreExec IPC Memory Debug DeviceEnum Driver Mmio Dma | CoreExec |
| driver-vmbus | `userland/capsule_driver_vmbus` | 632 | 1 | 0 | 3717 | IPC Memory Debug DeviceEnum Driver Dma |  |
| driver-vmmdev | `userland/capsule_driver_vmmdev` | 417 | 5 | 0 | 3717 | IPC Memory Debug DeviceEnum Driver Mmio Dma Pio InputSource |  |
| driver-vmmouse | `userland/capsule_driver_vmmouse` | 258 | 1 | 0 | 3717 | IPC Memory Debug Pio InputSource |  |
| driver-vmware-svga | `userland/capsule_driver_vmware_svga` | 802 | 5 | 0 | 6481 | IPC Memory Debug GraphicsSurfaceCreate DeviceEnum Driver Mmio Pio |  |
| driver-vmxnet3 | `userland/capsule_driver_vmxnet3` | 1272 | 38 | 16 | 3960 | IPC Memory Debug DeviceEnum Driver Mmio Dma |  |
| driver-xhci | `userland/capsule_driver_xhci` | 8154 | 77 | 1 | 3874 | IPC Memory Debug DeviceEnum Driver Mmio Irq Dma |  |
| entropy | `userland/capsule_entropy` | 312 | 4 | 1 | 3717 | IPC Memory |  |
| file-manager | `userland/capsule_file_manager` | 5815 | 1 | 0 | 19593 | CoreExec IPC Memory FileSystem Debug GraphicsDisplayQuery GraphicsSurfaceCreate |  |
| image-codec | `userland/capsule_image_codec` | 379 | 3 | 2 | 13011 | IPC Memory GraphicsSurfaceCreate GraphicsSurfaceMap |  |
| input-router | `userland/capsule_input_router` | 2514 | 1 | 0 | 3717 | IPC Memory InputConsumer |  |
| install | `userland/capsule_install` | 3045 | 3 | 2 | 24515 | CoreExec IPC Memory Crypto FileSystem Debug GraphicsDisplayQuery GraphicsSurfaceCreate DeviceEnum StoreWrite AttestRead |  |
| install-cli | `userland/tool_install` | 328 | 0 | 0 | 9763 | CoreExec IPC Memory FileSystem Debug DeviceEnum StoreWrite |  |
| installer | `userland/capsule_installer` | 694 | 1 | 0 | 21809 | CoreExec IPC Memory FileSystem SpawnBroker |  |
| keyring | `userland/capsule_keyring` | 3416 | 23 | 20 | 7556 | IPC Memory Crypto Keyring |  |
| linux | `userland/capsule_linux` | 43677 | 44 | 0 | 34517 | CoreExec Network IPC Memory Crypto FileSystem Debug GraphicsDisplayQuery GraphicsSurfaceCreate StoreWrite ForeignExec LocalSign StreamImport | StreamImport |
| login | `userland/capsule_login` | 836 | 6 | 4 | 3717 | IPC Memory GraphicsSurfaceCreate Keyring |  |
| market | `userland/capsule_market` | 1404 | 1 | 0 | 26095 | CoreExec IPC Memory FileSystem |  |
| model-fetch | `userland/capsule_model_fetch` | 2653 | 2 | 2 | 13239 | CoreExec Network IPC Memory Crypto StreamImport |  |
| net-anon | `userland/capsule_net_anon` | 11345 | 10 | 0 | 12433 | Network IPC Memory Crypto Debug |  |
| net-core | `userland/capsule_net_core` | 3885 | 2 | 1 | 21407 | CoreExec Network IPC Memory Crypto FileSystem Debug RegisterService |  |
| net-nym | `userland/capsule_net_nym` | 9087 | 10 | 8 | 9943 | Network IPC Memory Crypto Debug |  |
| net-sockets | `userland/capsule_net_sockets` | 1947 | 1 | 0 | 5057 | Network IPC Memory Debug |  |
| nox-settle | `userland/capsule_nox_settle` | 1238 | 1 | 0 | 20178 | Network IPC Memory Crypto |  |
| nsh-attest | `userland/capsule_nsh_attest` | 714 | 1 | 0 | 25511 | CoreExec IPC Memory Crypto FileSystem Debug AttestRead |  |
| nsh-front | `userland/capsule_nsh_front` | 1202 | 1 | 0 | 16475 | CoreExec Network IPC Memory Debug | CoreExec |
| policy | `userland/capsule_policy` | 1256 | 1 | 0 | 19412 | CoreExec IPC Memory FileSystem Debug PolicyPush |  |
| power | `userland/capsule_power` | 307 | 1 | 0 | 3717 | IPC Memory PowerControl |  |
| process-manager | `userland/capsule_process_manager` | 4105 | 3 | 0 | 18253 | CoreExec IPC Memory Debug GraphicsDisplayQuery GraphicsSurfaceCreate ProcessControl |  |
| proof-io | `userland/capsule_proof_io` | 44 | 1 | 0 | 3717 | IPC Memory Debug |  |
| prove | `userland/capsule_prove` | 2007 | 15 | 0 | 28381 | CoreExec IPC Memory Crypto FileSystem Debug GraphicsDisplayQuery GraphicsSurfaceCreate AttestRead StreamImport DeviceSecret |  |
| prove-fetch | `userland/capsule_prove_fetch` | 488 | 1 | 0 | 13426 | CoreExec Network IPC Memory Crypto Debug | CoreExec |
| ramfs | `userland/capsule_ramfs` | 673 | 1 | 0 | 3717 | IPC Memory Crypto |  |
| settings | `userland/capsule_settings` | 6708 | 3 | 0 | 21841 | CoreExec Network IPC Memory Crypto FileSystem Debug GraphicsDisplayQuery GraphicsSurfaceCreate DeviceEnum |  |
| setup-wizard | `userland/capsule_setup_wizard` | 3736 | 5 | 2 | 22652 | CoreExec IPC Memory Crypto FileSystem Debug GraphicsDisplayQuery GraphicsSurfaceCreate EnrolDevRoot Keyring |  |
| shield | `userland/capsule_shield` | 1335 | 0 | 0 | 29779 | CoreExec Network IPC Memory Crypto FileSystem Debug |  |
| simplex-ui | `userland/capsule_simplex_ui` | 2337 | 1 | 0 | 18366 | CoreExec IPC Memory Debug GraphicsDisplayQuery GraphicsSurfaceCreate |  |
| snake | `userland/capsule_snake` | 2867 | 1 | 0 | 19593 | CoreExec IPC Memory FileSystem Debug GraphicsDisplayQuery GraphicsSurfaceCreate |  |
| socks5 | `userland/capsule_socks5` | 2200 | 1 | 0 | 3717 | Network IPC Memory Debug |  |
| terminal | `userland/capsule_terminal` | 21089 | 19 | 12 | 40001 | CoreExec Network IPC Memory Crypto FileSystem Debug GraphicsDisplayQuery GraphicsSurfaceCreate SpawnWindow AppInstall AttestRead | SpawnWindow |
| text-editor | `userland/capsule_text_editor` | 7785 | 1 | 0 | 18253 | CoreExec IPC Memory FileSystem Debug GraphicsDisplayQuery GraphicsSurfaceCreate |  |
| toolkit | `userland/toolkit` | 9294 | 2 | 2 | 3717 | CoreExec IPC Memory | CoreExec |
| user-files | `userland/capsule_user_files` | 91 | 1 | 1 | 5937 | IPC Memory UserFiles |  |
| vfs | `userland/capsule_vfs` | 3640 | 4 | 0 | 3774 | IPC Memory Debug StoreWrite |  |
| video-player | `userland/capsule_video_player` | 3273 | 2 | 2 | 18586 | CoreExec IPC Memory FileSystem Debug GraphicsDisplayQuery GraphicsSurfaceCreate GraphicsSurfaceMap |  |
| wallet-nonos | `userland/capsule_wallet_nonos` | 20447 | 0 | 0 | 35529 | CoreExec Network IPC Memory Crypto FileSystem Debug GraphicsDisplayQuery GraphicsSurfaceCreate Keyring |  |
| wallpaper | `userland/capsule_wallpaper` | 1800 | 8 | 1 | 14170 | IPC Memory Debug GraphicsDisplayQuery GraphicsSurfaceCreate |  |
| wallpaper_catalog | `userland/capsule_wallpaper_catalog` | 300 | 1 | 0 | 18750 | CoreExec IPC Memory FileSystem |  |
| wm | `userland/capsule_wm` | 2837 | 1 | 0 | 3717 | IPC Memory |  |

C compiled into the standard image: `userland/nonos_qjs/vendor` (QuickJS-ng 0.15.1, quickjs.c 64,129 lines, libregexp 3,474, libunicode 2,069, dtoa 1,619; plus 2,426 lines of hand-written DOM bindings, eval shim and stubs), linked into `browser`; `third_party/minimp3` linked into `audio_player`. PQClean C is used by host tools and proofs.

Unique totals over the 109 components and their 208 in-tree crate directories: about 766,600 Rust LOC, 3,606 unsafe sites (2,061 in the kernel `src/`, 877 on the driver side), 1,231 of them with no SAFETY comment in the 6 lines above (heuristic, upper bound). The per-site list was produced with the inventory script and is kept with the audit notes, not in the tree.

## Not OS functionality, and where each is wired in

Listed for the maintainers' decision; nothing here is removed without it. Base
551bbd3470. "Embedded" means the standard kernel (`microkernel-full-gui` +
`nonos-server`) carries the image; "on every disk" means the store set that
`mk/40-run.mk` (`NONOS_STORE_DEMO_ENTRIES`, "every store a NONOS disk
carries, the QEMU disk and the stick") and `tools/nix/store.json`
(`demo`) pack onto install media; "signed" means the hash of the binary is in
every release receipt (`receipts/{standard,hardened,airgapped,core,qemu,dev}.json`)
and its manifest and id cert are in `nonos-data/trust/capsules/`, with
publisher keys in `nonos-data/trust/keys/key-manifest.json`.

| capsule | what it is | how it ships | wired in (besides its own directory) |
|---|---|---|---|
| `capsule_snake` | a game | embedded (`nonos-capsule-snake` via `microkernel-desktop-offline`), signed | kernel: `src/userspace/capsule_snake/`, `apps.rs`, `init/spawn_plan/apps.rs`, `init/instance_spawn/{apps_desk,named,service}.rs`, `from_vfs/load/baked_apps.rs`, `runner/profile_refuse.rs`, `services/registry/system_names.txt` (`app.snake`, `.1`, `.2` and their reply endpoints); desktop: `capsule_desktop_shell/src/state/apps/table.rs`, toolkit icons; proofs: `apps_proofs/src/snake_tests.rs`, `spawn_bound_proofs/src/tests/instance.rs`, `desktop_proofs/.../openers.rs`, `demo_screen_proofs/.../app_census.rs`; `tools/nonos-config`, `scripts/baselines/untested-crates.txt`; 63 doc pages. Reported removed from public main today; at 551bbd3470 the capsule is still present on public main |
| `capsule_game_2048` (`com.example`) | a game | on every disk, signed | `mk/20-build.mk`, `mk/40-run.mk`, `tools/nix/{capsules,store,inputs}.json`; proofs: `demo_screen_proofs` (`app_windows.rs`, `game_2048_palette.rs`, `main.rs`), `kernel_proofs/src/name_rule/tests.rs` |
| `capsule_gui_demo` (`com.example`) | a demo app | on every disk, signed | as 2048, and it is the reference package of the `.nonos` format: `tools/nonos-pack/tests/{admission_equiv,roundtrip}.rs` and `fixtures/`, `capsule_installer/.../pkg_verify.rs`, `capsule_desktop_shell/.../pkg_decode.rs`, `capsule_terminal/.../nox/pkg/summary.rs`, `tools/nonos-market-catalogue`. Removing it needs a production package to stand in as the fixture first |
| `capsule_hello` | hello-world app | signed; `nonos-capsule-hello` is in no image profile | `src/userspace/capsule_hello/`, `apps.rs`, `docs/userland/writing-an-app.md` uses it as the example app |
| `capsule_mdview` (`com.example`) | markdown viewer, a port showcase | signed, not on the disk or embedded | `apps_proofs/src/mdview*_tests.rs`, `demo_screen_proofs`, `policy_client/Cargo.toml` |
| `capsule_qrgen` (`com.example`) | QR generator, a port showcase | signed, not on the disk or embedded | `kernel_proofs/src/registry_names/form_tests.rs`, `demo_screen_proofs`, `policy_client/Cargo.toml` |
| `capsule_egui_proof`, `capsule_std_proof` | proofs that unmodified crates run | on every disk, signed | `mk/40-run.mk`, `tools/nix/store.json`; legitimate as tests, questionable on install media |
| `capsule_proof_io` | first-user-binary proof | embedded in standard, but init spawns it only with `capsule-serial-debug`, which standard drops (`src/userspace/init/entry.rs`): shipped and never run | `src/userspace/capsule_proof_io/`, init `run_user_entry_proof` |
| `capsule_tokio_smoke`, `capsule_input_proof`, `capsule_input_probe`, `capsule_smp_stress` | smoke and probe capsules | signed (tokio-smoke, input-*) or not; no image profile enables them | their kernel mirrors and proofs |
| `capsule_{csview,dotenv-linter,grex,huniq,jsonxf,pastel,tokei}` | ported command-line tools | signed | judgment for the maintainers: they are user tools, not OS functionality, and each is a third-party crate to keep patched |

## Evidence that points at nothing

- 14 kernel, ABI and security doc pages cite kernel files that do not exist
  at 551bbd3470 (the directory exists, the file does not; each named as `kernel:path`, a path in the tree at that commit): `kernel:src/process/caps.rs`
  (3 pages: `docs/abi/capabilities-changing-capabilities-at.md`,
  `docs/abi/syscalls-the-capability-check.md`,
  `docs/kernel/capabilities-granting-and-revoking.md`);
  `kernel:src/syscall/microkernel/dma.rs` (`docs/abi/broker-the-calls-dma-pio.md`,
  `driver_broker_abi.md`, `errors.md`); `kernel:src/syscall/microkernel/time.rs`
  (`docs/abi/errors.md`, `docs/kernel/timers.md`,
  `docs/security/tls-and-certificates.md`);
  `kernel:src/syscall/microkernel/device_release.rs` and
  `kernel:src/hardware/broker/claim/retire.rs` (`docs/kernel/hardware-broker-revocation.md`,
  `docs/internals/hardware-broker-gate.md`); `kernel:src/hardware/broker/claim/still_held.rs`
  (`docs/kernel/hardware-broker-mmio-dma.md`);
  `kernel:src/kernel_core/surface_registry/pin/dma_held.rs` (`docs/kernel/smp-lock-waits.md`);
  `kernel:src/arch/x86_64/iommu/amd_vi/intr.rs` (`docs/kernel/iommu-the-posture-line.md`);
  `kernel:src/arch/x86_64/amd_vi/dte.rs` (`docs/security/checking-the-claims-every-capability-and.md`);
  `kernel:src/arch/x86_64/acpi/power_button.rs` (`docs/hardware/matrix-sources.md`,
  `docs/security/device-secrets-and-keys.md`); `kernel:src/arch/aarch64/security/pac/init.rs`
  (`docs/architectures/aarch64.md`); `kernel:src/security/entropy_capsule/capability.rs`
  (`docs/security/randomness-services.md`); `kernel:src/drivers/virtio_rng`
  (`docs/security/audits/drivers/media.md`);
  `kernel:src/userspace/capsule_driver_usb_hid/client/probe.rs`
  (`docs/security/audits/drivers/usb-hid-and-input.md`). A claim checked
  against a file that is not there is not checked. Found by resolving every
  path in every `.md` against the tree and against the directory of the citing file; crate-relative and upstream paths were set aside by hand, so
  this list is the certain part, not all of it.
- `docs/abi/ipc-who-may-send.md` says a send to the keyring needs only
  IPC; `src/services/registry/policy.rs` KEY_SERVICES adds the Keyring bit
  (found by the native-git session while designing credential storage).
- 32 of 140 `nonos-capsule-*` features are enabled by no image profile in
  `tools/nix/config.nix` (standard, server, hardened, airgapped, qemu, dev,
  selftest, gauntlet, core), among them `hello`, `std-proof`, `tokio-smoke`,
  `input-proof`, `input-probe`, `shield-vectors`, `ripgrep`, `sd`, `clock`,
  `image-viewer`, `payment`, `nonos-install`, the legacy split network stack
  (`net-l2`, `-ip`, `-udp`, `-tcp`, `-dhcp`, `-dns`, `-ntp`, built only by the
  make `microkernel-net-*` lanes) and 14 drivers (`ax88179`, `ccid`,
  `cdc-acm`, `fido`, `gpio`, `intel-display`, `netvsc`, `rtl8153`, `spi`,
  `spi-hid`, `storvsc`, `usb-mic`, `uvc`). Their proofs pass against code no
  flake image boots. `docs/hardware/coverage-parts.tsv` says so for the
  drivers it lists ("driver exists, in no image", "held out of Standard"), so
  that table is honest; the 2026-10-25 serial logs under
  `docs/hardware/evidence/` name `ccid`, `fido` and `uvc`, from a build no
  profile produces today.
