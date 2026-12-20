# IPC: service ports 4310 to 4575

Part of [IPC](ipc.md).

Ports 4310 to 4575 of the [well-known service ports](ipc-ports.md#well-known-service-ports).

| Port | Service | Reply port | Capsule |
|---|---|---|---|
| 4310 | `compositor` | 4311 | `compositor` |
| 4320 | `input_router` | 4321 | `capsule_input_router` |
| 4330 | `wm` | 4331 | `capsule_wm` |
| 4340 | `wallpaper` | 4341 | `capsule_wallpaper` |
| 4342 | `driver.bt_usb0` | 4343 | `capsule_driver_bt_usb` |
| 4400 | `net.l2` | 4401 | `capsule_net_l2` |
| 4402 | `net.ip` | 4403 | `capsule_net_ip` |
| 4410 | `desktop_shell` | 4411 | `capsule_desktop_shell` |
| 4412 | `image_codec` | 4413 | `capsule_image_codec` |
| 4414 | `clipboard` | 4415 | `capsule_clipboard` |
| 4416 | `login` | 4417 | `capsule_login` |
| 4420 | `net.udp` | 4421 | `capsule_net_udp` |
| 4424 | `user_files` | 4425 | `capsule_user_files` |
| 4430 | `net.tcp` | 4431 | `capsule_net_tcp` |
| 4440 | `net.dhcp.client` | 4441 | `capsule_net_dhcp` |
| 4444 | `attest` | 4445 | `capsule_attest` |
| 4446 | `power.off` | 4449 | `capsule_power`, its second name: the shell wiped power-off |
| 4448 | `power` | 4449 | `capsule_power` |
| 4450 | `net.dns` | 4451 | `capsule_net_dns` |
| 4452 | `net.raw` | 4453 | `capsule_net_raw`, only in a lab build |
| 4454 | `lab.probe` | 4455 | `capsule_lab_probe`, the check of net.raw in a lab build |
| 4460 | `net.sockets` | 4461 | `capsule_net_sockets` |
| 4470 | `net.nym` | 4471 | `capsule_net_nym` |
| 4480 | `net.core` | 4481 | `capsule_net_core` |
| 4482 | `net.ntp.client` | 4483 | `capsule_net_ntp` |
| 4484 | `net.anon` | 4485 | `capsule_net_anon` |
| 4486 | `nsh.attest` | 4487 | `capsule_nsh_attest` |
| 4488 | `nsh.front` | 4489 | `capsule_nsh_front` |
| 4500 | `proof_io` | 4501 | `capsule_proof_io` |
| 4502 | `std_proof` | 4503 | `capsule_std_proof` |
| 4504 | `tokio_smoke` | 4505 | `capsule_tokio_smoke` |
| 4506 | `spawn_proof` | 4507 | `capsule_spawn_proof` |
| 4508 | `driver.uhci0` | 4509 | `capsule_driver_uhci` |
| 4510 | `driver.ohci0` | 4511 | `capsule_driver_ohci` |
| 4512 | `driver.ehci0` | 4513 | `capsule_driver_ehci` |
| 4516 | `driver.usb_hub0` | 4517 | `capsule_driver_usb_hub` |
| 4518 | `driver.uvc0` | 4519 | `capsule_driver_uvc` |
| 4520 | `driver.usb_mic0` | 4521 | `capsule_driver_usb_mic` |
| 4522 | `driver.cdc_acm0` | 4523 | `capsule_driver_cdc_acm` |
| 4524 | `driver.ccid0` | 4525 | `capsule_driver_ccid` |
| 4526 | `driver.fido0` | 4527 | `capsule_driver_fido` |
| 4528 | `driver.spi0` | 4529 | `capsule_driver_spi` |
| 4530 | `acpi` | 4531 | `capsule_acpi` |
| 4532 | `std_tests` | 4533 | `capsule_std_tests` |
| 4534 | `driver.spi_hid0` | 4535 | `capsule_driver_spi_hid` |
| 4544 | `go_tests` | 4545 | `capsule_go_tests` |
| 4552 | `go_proof` | 4553 | `capsule_go_proof` |
| 4572 | `driver.bootfb0` | 4573 | `capsule_driver_bootfb` |
| 4574 | `driver.intel_display0` | 4575 | `capsule_driver_intel_display` |
