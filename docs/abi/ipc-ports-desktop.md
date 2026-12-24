# IPC: service ports 4310 to 4575

Part of [IPC](ipc.md).

Ports 4310 to 4575 of the [well-known service ports](ipc-ports.md#well-known-service-ports).

| Port | Service | Reply port | Capsule |
|---|---|---|---|
| [4310](../../userland/compositor/Capsule.mk#L12 "service:4310") | `compositor` | [4311](../../userland/compositor/Capsule.mk#L13 "reply:4311") | `compositor` |
| [4320](../../userland/capsule_input_router/Capsule.mk#L12 "service:4320") | `input_router` | [4321](../../userland/capsule_input_router/Capsule.mk#L13 "reply:4321") | `capsule_input_router` |
| [4330](../../userland/capsule_wm/Capsule.mk#L14 "service:4330") | `wm` | [4331](../../userland/capsule_wm/Capsule.mk#L15 "reply:4331") | `capsule_wm` |
| [4340](../../userland/capsule_wallpaper/Capsule.mk#L8 "service:4340") | `wallpaper` | [4341](../../userland/capsule_wallpaper/Capsule.mk#L9 "reply:4341") | `capsule_wallpaper` |
| [4342](../../userland/capsule_driver_bt_usb/Capsule.mk#L16 "service:4342") | `driver.bt_usb0` | [4343](../../userland/capsule_driver_bt_usb/Capsule.mk#L17 "reply:4343") | `capsule_driver_bt_usb` |
| [4400](../../userland/capsule_net_l2/Capsule.mk#L13 "service:4400") | `net.l2` | [4401](../../userland/capsule_net_l2/Capsule.mk#L14 "reply:4401") | `capsule_net_l2` |
| [4402](../../userland/capsule_net_ip/Capsule.mk#L14 "service:4402") | `net.ip` | [4403](../../userland/capsule_net_ip/Capsule.mk#L15 "reply:4403") | `capsule_net_ip` |
| [4410](../../userland/capsule_desktop_shell/Capsule.mk#L12 "service:4410") | `desktop_shell` | [4411](../../userland/capsule_desktop_shell/Capsule.mk#L13 "reply:4411") | `capsule_desktop_shell` |
| [4412](../../userland/capsule_image_codec/Capsule.mk#L8 "service:4412") | `image_codec` | [4413](../../userland/capsule_image_codec/Capsule.mk#L9 "reply:4413") | `capsule_image_codec` |
| [4414](../../userland/capsule_clipboard/Capsule.mk#L8 "service:4414") | `clipboard` | [4415](../../userland/capsule_clipboard/Capsule.mk#L9 "reply:4415") | `capsule_clipboard` |
| [4416](../../userland/capsule_login/Capsule.mk#L8 "service:4416") | `login` | [4417](../../userland/capsule_login/Capsule.mk#L9 "reply:4417") | `capsule_login` |
| [4420](../../userland/capsule_net_udp/Capsule.mk#L12 "service:4420") | `net.udp` | [4421](../../userland/capsule_net_udp/Capsule.mk#L13 "reply:4421") | `capsule_net_udp` |
| [4424](../../userland/capsule_user_files/Capsule.mk#L8 "service:4424") | `user_files` | [4425](../../userland/capsule_user_files/Capsule.mk#L9 "reply:4425") | `capsule_user_files` |
| [4430](../../userland/capsule_net_tcp/Capsule.mk#L14 "service:4430") | `net.tcp` | [4431](../../userland/capsule_net_tcp/Capsule.mk#L15 "reply:4431") | `capsule_net_tcp` |
| [4440](../../userland/capsule_net_dhcp/Capsule.mk#L14 "service:4440") | `net.dhcp.client` | [4441](../../userland/capsule_net_dhcp/Capsule.mk#L15 "reply:4441") | `capsule_net_dhcp` |
| [4444](../../userland/capsule_attest/Capsule.mk#L8 "service:4444") | `attest` | [4445](../../userland/capsule_attest/Capsule.mk#L9 "reply:4445") | `capsule_attest` |
| [4446](../../userland/capsule_power/Capsule.mk#L13 "service:4446") | `power.off` | [4449](../../userland/capsule_power/Capsule.mk#L9 "reply:4449") | `capsule_power`, its second name: the shell wiped power-off |
| [4448](../../userland/capsule_power/Capsule.mk#L8 "service:4448") | `power` | [4449](../../userland/capsule_power/Capsule.mk#L9 "reply:4449") | `capsule_power` |
| [4450](../../userland/capsule_net_dns/Capsule.mk#L12 "service:4450") | `net.dns` | [4451](../../userland/capsule_net_dns/Capsule.mk#L13 "reply:4451") | `capsule_net_dns` |
| [4452](../../userland/capsule_net_raw/Capsule.mk#L11 "service:4452") | `net.raw` | [4453](../../userland/capsule_net_raw/Capsule.mk#L12 "reply:4453") | `capsule_net_raw`, only in a lab build |
| [4454](../../userland/capsule_lab_probe/Capsule.mk#L12 "service:4454") | `lab.probe` | [4455](../../userland/capsule_lab_probe/Capsule.mk#L13 "reply:4455") | `capsule_lab_probe`, the check of net.raw in a lab build |
| [4460](../../userland/capsule_net_sockets/Capsule.mk#L12 "service:4460") | `net.sockets` | [4461](../../userland/capsule_net_sockets/Capsule.mk#L13 "reply:4461") | `capsule_net_sockets` |
| [4470](../../userland/capsule_net_nym/Capsule.mk#L11 "service:4470") | `net.nym` | [4471](../../userland/capsule_net_nym/Capsule.mk#L12 "reply:4471") | `capsule_net_nym` |
| [4480](../../userland/capsule_net_core/Capsule.mk#L13 "service:4480") | `net.core` | [4481](../../userland/capsule_net_core/Capsule.mk#L14 "reply:4481") | `capsule_net_core` |
| [4482](../../userland/capsule_net_ntp/Capsule.mk#L11 "service:4482") | `net.ntp.client` | [4483](../../userland/capsule_net_ntp/Capsule.mk#L12 "reply:4483") | `capsule_net_ntp` |
| [4484](../../userland/capsule_net_anon/Capsule.mk#L12 "service:4484") | `net.anon` | [4485](../../userland/capsule_net_anon/Capsule.mk#L13 "reply:4485") | `capsule_net_anon` |
| [4486](../../userland/capsule_nsh_attest/Capsule.mk#L17 "service:4486") | `nsh.attest` | [4487](../../userland/capsule_nsh_attest/Capsule.mk#L18 "reply:4487") | `capsule_nsh_attest` |
| [4488](../../userland/capsule_nsh_front/Capsule.mk#L16 "service:4488") | `nsh.front` | [4489](../../userland/capsule_nsh_front/Capsule.mk#L17 "reply:4489") | `capsule_nsh_front` |
| [4500](../../userland/capsule_proof_io/Capsule.mk#L14 "service:4500") | `proof_io` | [4501](../../userland/capsule_proof_io/Capsule.mk#L15 "reply:4501") | `capsule_proof_io` |
| [4502](../../userland/capsule_std_proof/Capsule.mk#L16 "service:4502") | `std_proof` | [4503](../../userland/capsule_std_proof/Capsule.mk#L17 "reply:4503") | `capsule_std_proof` |
| [4504](../../userland/capsule_tokio_smoke/Capsule.mk#L22 "service:4504") | `tokio_smoke` | [4505](../../userland/capsule_tokio_smoke/Capsule.mk#L23 "reply:4505") | `capsule_tokio_smoke` |
| [4506](../../userland/capsule_spawn_proof/Capsule.mk#L17 "service:4506") | `spawn_proof` | [4507](../../userland/capsule_spawn_proof/Capsule.mk#L18 "reply:4507") | `capsule_spawn_proof` |
| [4508](../../userland/capsule_driver_uhci/Capsule.mk#L12 "service:4508") | `driver.uhci0` | [4509](../../userland/capsule_driver_uhci/Capsule.mk#L13 "reply:4509") | `capsule_driver_uhci` |
| [4510](../../userland/capsule_driver_ohci/Capsule.mk#L12 "service:4510") | `driver.ohci0` | [4511](../../userland/capsule_driver_ohci/Capsule.mk#L13 "reply:4511") | `capsule_driver_ohci` |
| [4512](../../userland/capsule_driver_ehci/Capsule.mk#L12 "service:4512") | `driver.ehci0` | [4513](../../userland/capsule_driver_ehci/Capsule.mk#L13 "reply:4513") | `capsule_driver_ehci` |
| [4516](../../userland/capsule_driver_usb_hub/Capsule.mk#L13 "service:4516") | `driver.usb_hub0` | [4517](../../userland/capsule_driver_usb_hub/Capsule.mk#L14 "reply:4517") | `capsule_driver_usb_hub` |
| [4518](../../userland/capsule_driver_uvc/Capsule.mk#L14 "service:4518") | `driver.uvc0` | [4519](../../userland/capsule_driver_uvc/Capsule.mk#L15 "reply:4519") | `capsule_driver_uvc` |
| [4520](../../userland/capsule_driver_usb_mic/Capsule.mk#L14 "service:4520") | `driver.usb_mic0` | [4521](../../userland/capsule_driver_usb_mic/Capsule.mk#L15 "reply:4521") | `capsule_driver_usb_mic` |
| [4522](../../userland/capsule_driver_cdc_acm/Capsule.mk#L14 "service:4522") | `driver.cdc_acm0` | [4523](../../userland/capsule_driver_cdc_acm/Capsule.mk#L15 "reply:4523") | `capsule_driver_cdc_acm` |
| [4524](../../userland/capsule_driver_ccid/Capsule.mk#L14 "service:4524") | `driver.ccid0` | [4525](../../userland/capsule_driver_ccid/Capsule.mk#L15 "reply:4525") | `capsule_driver_ccid` |
| [4526](../../userland/capsule_driver_fido/Capsule.mk#L14 "service:4526") | `driver.fido0` | [4527](../../userland/capsule_driver_fido/Capsule.mk#L15 "reply:4527") | `capsule_driver_fido` |
| [4528](../../userland/capsule_driver_spi/Capsule.mk#L14 "service:4528") | `driver.spi0` | [4529](../../userland/capsule_driver_spi/Capsule.mk#L15 "reply:4529") | `capsule_driver_spi` |
| [4530](../../userland/capsule_acpi/Capsule.mk#L16 "service:4530") | `acpi` | [4531](../../userland/capsule_acpi/Capsule.mk#L17 "reply:4531") | `capsule_acpi` |
| [4532](../../userland/capsule_std_tests/Capsule.mk#L17 "service:4532") | `std_tests` | [4533](../../userland/capsule_std_tests/Capsule.mk#L18 "reply:4533") | `capsule_std_tests` |
| [4534](../../userland/capsule_driver_spi_hid/Capsule.mk#L13 "service:4534") | `driver.spi_hid0` | [4535](../../userland/capsule_driver_spi_hid/Capsule.mk#L14 "reply:4535") | `capsule_driver_spi_hid` |
| [4544](../../userland/capsule_go_tests/Capsule.mk#L30 "service:4544") | `go_tests` | [4545](../../userland/capsule_go_tests/Capsule.mk#L31 "reply:4545") | `capsule_go_tests` |
| [4552](../../userland/capsule_go_proof/Capsule.mk#L27 "service:4552") | `go_proof` | [4553](../../userland/capsule_go_proof/Capsule.mk#L28 "reply:4553") | `capsule_go_proof` |
| [4556](../../userland/capsule_driver_apple_hid/Capsule.mk#L12 "service:4556") | `driver.apple_hid0` | [4557](../../userland/capsule_driver_apple_hid/Capsule.mk#L13 "reply:4557") | `capsule_driver_apple_hid` |
| [4572](../../userland/capsule_driver_bootfb/Capsule.mk#L13 "service:4572") | `driver.bootfb0` | [4573](../../userland/capsule_driver_bootfb/Capsule.mk#L14 "reply:4573") | `capsule_driver_bootfb` |
| [4574](../../userland/capsule_driver_intel_display/Capsule.mk#L13 "service:4574") | `driver.intel_display0` | [4575](../../userland/capsule_driver_intel_display/Capsule.mk#L14 "reply:4575") | `capsule_driver_intel_display` |
