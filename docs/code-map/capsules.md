# Code map: capsules

The 123 `capsule_*` app and service directories and the 67 `capsule_driver_*` driver directories under `userland/`. A capsule is admitted at spawn by a v5 Poseidon path folded to the kernel root, with no proof checked per capsule [`src/security/capsule_attest/path.rs:17`](../../src/security/capsule_attest/path.rs#L17 "NZKPATH2"). Back to [userland](userland.md).

## Apps and services

123 directories, 11,950 tracked files, 729,153 lines (2026-12-20). Each declares slug, handle, endpoints and capability word in its `Capsule.mk` [`userland/capsule_hello/Capsule.mk:11`](../../userland/capsule_hello/Capsule.mk#L11 "CAPSULE_REQUIRED_CAPS"). Two have no `Capsule.mk`: `capsule_gui_proof` and `capsule_hwreport`.

| Member | Member | Member | Member |
|---|---|---|---|
| [capsule_about](../../userland/capsule_about/README.md) | [capsule_acpi](../../userland/capsule_acpi/README.md) | [capsule_app_store](../../userland/capsule_app_store/README.md) | [capsule_attack](../../userland/capsule_attack/README.md) |
| [capsule_attest](../../userland/capsule_attest/README.md) | [capsule_audio](../../userland/capsule_audio/README.md) | [capsule_audio_player](../../userland/capsule_audio_player/README.md) | [capsule_boot_splash](../../userland/capsule_boot_splash/README.md) |
| [capsule_browser](../../userland/capsule_browser/README.md) | [capsule_calculator](../../userland/capsule_calculator/README.md) | [capsule_cc_test](../../userland/capsule_cc_test/README.md) | [capsule_city](../../userland/capsule_city/README.md) |
| [capsule_clipboard](../../userland/capsule_clipboard/README.md) | [capsule_clock](../../userland/capsule_clock/README.md) | [capsule_cpython](../../userland/capsule_cpython/README.md) | [capsule_crypto](../../userland/capsule_crypto/README.md) |
| [capsule_csview](../../userland/capsule_csview/README.md) | [capsule_desktop_shell](../../userland/capsule_desktop_shell/README.md) | [capsule_dotenv-linter](../../userland/capsule_dotenv-linter/README.md) | [capsule_echo](../../userland/capsule_echo/README.md) |
| [capsule_egui_proof](../../userland/capsule_egui_proof/README.md) | [capsule_elixir_test](../../userland/capsule_elixir_test/README.md) | [capsule_entropy](../../userland/capsule_entropy/README.md) | [capsule_erlang_test](../../userland/capsule_erlang_test/README.md) |
| [capsule_file_manager](../../userland/capsule_file_manager/README.md) | [capsule_game_2048](../../userland/capsule_game_2048/README.md) | [capsule_go_proof](../../userland/capsule_go_proof/README.md) | [capsule_go_std](../../userland/capsule_go_std/README.md) |
| [capsule_go_test](../../userland/capsule_go_test/README.md) | [capsule_go_tests](../../userland/capsule_go_tests/README.md) | [capsule_grex](../../userland/capsule_grex/README.md) | [capsule_gui_demo](../../userland/capsule_gui_demo/README.md) |
| [capsule_gui_proof](../../userland/capsule_gui_proof/README.md) | [capsule_haskell_test](../../userland/capsule_haskell_test/README.md) | [capsule_hello](../../userland/capsule_hello/README.md) | [capsule_huniq](../../userland/capsule_huniq/README.md) |
| [capsule_hwreport](../../userland/capsule_hwreport/README.md) | [capsule_image_codec](../../userland/capsule_image_codec/README.md) | [capsule_image_viewer](../../userland/capsule_image_viewer/README.md) | [capsule_input_probe](../../userland/capsule_input_probe/README.md) |
| [capsule_input_proof](../../userland/capsule_input_proof/README.md) | [capsule_input_router](../../userland/capsule_input_router/README.md) | [capsule_install](../../userland/capsule_install/README.md) | [capsule_installer](../../userland/capsule_installer/README.md) |
| [capsule_java_test](../../userland/capsule_java_test/README.md) | [capsule_js](../../userland/capsule_js/README.md) | [capsule_jsonxf](../../userland/capsule_jsonxf/README.md) | [capsule_keyring](../../userland/capsule_keyring/README.md) |
| [capsule_lab_probe](../../userland/capsule_lab_probe/README.md) | [capsule_libc_test](../../userland/capsule_libc_test/README.md) | [capsule_libcxx_test](../../userland/capsule_libcxx_test/README.md) | [capsule_linux](../../userland/capsule_linux/README.md) |
| [capsule_login](../../userland/capsule_login/README.md) | [capsule_lua_test](../../userland/capsule_lua_test/README.md) | [capsule_market](../../userland/capsule_market/README.md) | [capsule_mdview](../../userland/capsule_mdview/README.md) |
| [capsule_model_fetch](../../userland/capsule_model_fetch/README.md) | [capsule_net_anon](../../userland/capsule_net_anon/README.md) | [capsule_net_core](../../userland/capsule_net_core/README.md) | [capsule_net_dhcp](../../userland/capsule_net_dhcp/README.md) |
| [capsule_net_dns](../../userland/capsule_net_dns/README.md) | [capsule_net_ip](../../userland/capsule_net_ip/README.md) | [capsule_net_l2](../../userland/capsule_net_l2/README.md) | [capsule_net_ntp](../../userland/capsule_net_ntp/README.md) |
| [capsule_net_nym](../../userland/capsule_net_nym/README.md) | [capsule_net_raw](../../userland/capsule_net_raw/README.md) | [capsule_net_sockets](../../userland/capsule_net_sockets/README.md) | [capsule_net_tcp](../../userland/capsule_net_tcp/README.md) |
| [capsule_net_udp](../../userland/capsule_net_udp/README.md) | [capsule_nonos_install](../../userland/capsule_nonos_install/README.md) | [capsule_nox_probe](../../userland/capsule_nox_probe/README.md) | [capsule_nox_settle](../../userland/capsule_nox_settle/README.md) |
| [capsule_nsh_attest](../../userland/capsule_nsh_attest/README.md) | [capsule_nsh_front](../../userland/capsule_nsh_front/README.md) | [capsule_ocaml_test](../../userland/capsule_ocaml_test/README.md) | [capsule_pastel](../../userland/capsule_pastel/README.md) |
| [capsule_payment](../../userland/capsule_payment/README.md) | [capsule_perl_test](../../userland/capsule_perl_test/README.md) | [capsule_php_test](../../userland/capsule_php_test/README.md) | [capsule_policy](../../userland/capsule_policy/README.md) |
| [capsule_power](../../userland/capsule_power/README.md) | [capsule_process_manager](../../userland/capsule_process_manager/README.md) | [capsule_proof_io](../../userland/capsule_proof_io/README.md) | [capsule_prove](../../userland/capsule_prove/README.md) |
| [capsule_prove_fetch](../../userland/capsule_prove_fetch/README.md) | [capsule_qrgen](../../userland/capsule_qrgen/README.md) | [capsule_r_test](../../userland/capsule_r_test/README.md) | [capsule_ramfs](../../userland/capsule_ramfs/README.md) |
| [capsule_recon_probe](../../userland/capsule_recon_probe/README.md) | [capsule_records](../../userland/capsule_records/README.md) | [capsule_ripgrep](../../userland/capsule_ripgrep/README.md) | [capsule_ruby_test](../../userland/capsule_ruby_test/README.md) |
| [capsule_rustc_test](../../userland/capsule_rustc_test/README.md) | [capsule_sd](../../userland/capsule_sd/README.md) | [capsule_settings](../../userland/capsule_settings/README.md) | [capsule_setup_wizard](../../userland/capsule_setup_wizard/README.md) |
| [capsule_sh](../../userland/capsule_sh/README.md) | [capsule_shield](../../userland/capsule_shield/README.md) | [capsule_shield_vectors](../../userland/capsule_shield_vectors/README.md) | [capsule_simplex_ui](../../userland/capsule_simplex_ui/README.md) |
| [capsule_smp_stress](../../userland/capsule_smp_stress/README.md) | [capsule_socks5](../../userland/capsule_socks5/README.md) | [capsule_spawn_proof](../../userland/capsule_spawn_proof/README.md) | [capsule_std_proof](../../userland/capsule_std_proof/README.md) |
| [capsule_std_tests](../../userland/capsule_std_tests/README.md) | [capsule_swift_embedded_test](../../userland/capsule_swift_embedded_test/README.md) | [capsule_terminal](../../userland/capsule_terminal/README.md) | [capsule_test262](../../userland/capsule_test262/README.md) |
| [capsule_text_editor](../../userland/capsule_text_editor/README.md) | [capsule_tide](../../userland/capsule_tide/README.md) | [capsule_tokei](../../userland/capsule_tokei/README.md) | [capsule_tokio_smoke](../../userland/capsule_tokio_smoke/README.md) |
| [capsule_user_files](../../userland/capsule_user_files/README.md) | [capsule_vfs](../../userland/capsule_vfs/README.md) | [capsule_video_player](../../userland/capsule_video_player/README.md) | [capsule_wallet_nonos](../../userland/capsule_wallet_nonos/README.md) |
| [capsule_wallpaper](../../userland/capsule_wallpaper/README.md) | [capsule_wallpaper_catalog](../../userland/capsule_wallpaper_catalog/README.md) | [capsule_wasm](../../userland/capsule_wasm/README.md) | [capsule_wasm_spec](../../userland/capsule_wasm_spec/README.md) |
| [capsule_wm](../../userland/capsule_wm/README.md) | [capsule_zig_std](../../userland/capsule_zig_std/README.md) | [capsule_zig_test](../../userland/capsule_zig_test/README.md) |  |

## Drivers

68 directories, 5,667 files, 285,809 lines (2026-12-24). The [drivers](../drivers/README.md) section says which page covers each device and how the broker confines a driver [`docs/drivers/README.md:3`](../../docs/drivers/README.md#drivers "driver").

| Member | Member | Member | Member |
|---|---|---|---|
| [capsule_driver_ac97](../../userland/capsule_driver_ac97/README.md) | [capsule_driver_ahci](../../userland/capsule_driver_ahci/README.md) | [capsule_driver_apple_hid](../../userland/capsule_driver_apple_hid/README.md) | [capsule_driver_ax88179](../../userland/capsule_driver_ax88179/README.md) |
| [capsule_driver_bga](../../userland/capsule_driver_bga/README.md) | [capsule_driver_bootfb](../../userland/capsule_driver_bootfb/README.md) | [capsule_driver_bt_usb](../../userland/capsule_driver_bt_usb/README.md) | [capsule_driver_buslogic](../../userland/capsule_driver_buslogic/README.md) |
| [capsule_driver_ccid](../../userland/capsule_driver_ccid/README.md) | [capsule_driver_cdc_acm](../../userland/capsule_driver_cdc_acm/README.md) | [capsule_driver_cdc_ecm](../../userland/capsule_driver_cdc_ecm/README.md) | [capsule_driver_cdc_ncm](../../userland/capsule_driver_cdc_ncm/README.md) |
| [capsule_driver_e1000](../../userland/capsule_driver_e1000/README.md) | [capsule_driver_e1000e](../../userland/capsule_driver_e1000e/README.md) | [capsule_driver_ehci](../../userland/capsule_driver_ehci/README.md) | [capsule_driver_fido](../../userland/capsule_driver_fido/README.md) |
| [capsule_driver_gpio](../../userland/capsule_driver_gpio/README.md) | [capsule_driver_hda](../../userland/capsule_driver_hda/README.md) | [capsule_driver_i2c_hid](../../userland/capsule_driver_i2c_hid/README.md) | [capsule_driver_i2c_pci](../../userland/capsule_driver_i2c_pci/README.md) |
| [capsule_driver_igb](../../userland/capsule_driver_igb/README.md) | [capsule_driver_igc](../../userland/capsule_driver_igc/README.md) | [capsule_driver_intel_display](../../userland/capsule_driver_intel_display/README.md) | [capsule_driver_iwlwifi](../../userland/capsule_driver_iwlwifi/README.md) |
| [capsule_driver_ixgbe](../../userland/capsule_driver_ixgbe/README.md) | [capsule_driver_mpt](../../userland/capsule_driver_mpt/README.md) | [capsule_driver_mt7921](../../userland/capsule_driver_mt7921/README.md) | [capsule_driver_netvsc](../../userland/capsule_driver_netvsc/README.md) |
| [capsule_driver_nvme](../../userland/capsule_driver_nvme/README.md) | [capsule_driver_ohci](../../userland/capsule_driver_ohci/README.md) | [capsule_driver_pcnet](../../userland/capsule_driver_pcnet/README.md) | [capsule_driver_piix_ide](../../userland/capsule_driver_piix_ide/README.md) |
| [capsule_driver_ps2_input](../../userland/capsule_driver_ps2_input/README.md) | [capsule_driver_pvscsi](../../userland/capsule_driver_pvscsi/README.md) | [capsule_driver_rndis](../../userland/capsule_driver_rndis/README.md) | [capsule_driver_rtl8139](../../userland/capsule_driver_rtl8139/README.md) |
| [capsule_driver_rtl8153](../../userland/capsule_driver_rtl8153/README.md) | [capsule_driver_rtl8169](../../userland/capsule_driver_rtl8169/README.md) | [capsule_driver_rtl8821ce](../../userland/capsule_driver_rtl8821ce/README.md) | [capsule_driver_rtl8822ce](../../userland/capsule_driver_rtl8822ce/README.md) |
| [capsule_driver_rtl8852be](../../userland/capsule_driver_rtl8852be/README.md) | [capsule_driver_rtsx](../../userland/capsule_driver_rtsx/README.md) | [capsule_driver_sdhci](../../userland/capsule_driver_sdhci/README.md) | [capsule_driver_smbus](../../userland/capsule_driver_smbus/README.md) |
| [capsule_driver_spi](../../userland/capsule_driver_spi/README.md) | [capsule_driver_spi_hid](../../userland/capsule_driver_spi_hid/README.md) | [capsule_driver_storvsc](../../userland/capsule_driver_storvsc/README.md) | [capsule_driver_tulip](../../userland/capsule_driver_tulip/README.md) |
| [capsule_driver_ufs](../../userland/capsule_driver_ufs/README.md) | [capsule_driver_uhci](../../userland/capsule_driver_uhci/README.md) | [capsule_driver_usb_audio](../../userland/capsule_driver_usb_audio/README.md) | [capsule_driver_usb_hid](../../userland/capsule_driver_usb_hid/README.md) |
| [capsule_driver_usb_hub](../../userland/capsule_driver_usb_hub/README.md) | [capsule_driver_usb_mic](../../userland/capsule_driver_usb_mic/README.md) | [capsule_driver_usb_msc](../../userland/capsule_driver_usb_msc/README.md) | [capsule_driver_uvc](../../userland/capsule_driver_uvc/README.md) |
| [capsule_driver_virtio_blk](../../userland/capsule_driver_virtio_blk/README.md) | [capsule_driver_virtio_gpu](../../userland/capsule_driver_virtio_gpu/README.md) | [capsule_driver_virtio_input](../../userland/capsule_driver_virtio_input/README.md) | [capsule_driver_virtio_net](../../userland/capsule_driver_virtio_net/README.md) |
| [capsule_driver_virtio_rng](../../userland/capsule_driver_virtio_rng/README.md) | [capsule_driver_virtio_scsi](../../userland/capsule_driver_virtio_scsi/README.md) | [capsule_driver_vmbus](../../userland/capsule_driver_vmbus/README.md) | [capsule_driver_vmmdev](../../userland/capsule_driver_vmmdev/README.md) |
| [capsule_driver_vmmouse](../../userland/capsule_driver_vmmouse/README.md) | [capsule_driver_vmware_svga](../../userland/capsule_driver_vmware_svga/README.md) | [capsule_driver_vmxnet3](../../userland/capsule_driver_vmxnet3/README.md) | [capsule_driver_xhci](../../userland/capsule_driver_xhci/README.md) |

## Limits

- A directory here is in the tree; whether it is in a release image is the enrolled set, listed in [capsules a to d](../reference/capsules-a-d.md) and its siblings, not this page.

## Check it yourself

```sh
git ls-files 'userland/*/Capsule.mk' | awk -F/ 'NF==3' | wc -l
```
