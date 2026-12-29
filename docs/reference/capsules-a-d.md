# Capsules: a to d

Part of the [generated reference](README.md).

87 capsules, by slug. Required caps are granted at spawn; optional caps may be granted on request, up to the ceiling. A dev-only capsule never ships in a release image.

`python3 tools/doc_ref/doc_ref.py` writes this page from `tools/nix/capsules.json` and `abi/caps.toml`. Edit the source and run it again; `--check` fails when the page and the source differ.

| Capsule | Source | Required caps | Optional caps | Service endpoint | Dev only |
|---|---|---|---|---|---|
| `about` | `userland/capsule_about` | CORE_EXEC, IPC, MEMORY, GRAPHICS_DISPLAY_QUERY, GRAPHICS_SURFACE_CREATE, ATTEST_READ | DEBUG | `service:4710:app.about` | no |
| `acpi` | `userland/capsule_acpi` | IPC, MEMORY, DEVICE_ENUM, DRIVER, IRQ, ACPI_OWNER, POWER_CONTROL | DEBUG | `service:4530:acpi` | no |
| `agent` | `userland/tool_agent` | CORE_EXEC, IPC, MEMORY, FILE_SYSTEM | DEBUG | `service:5018:tool.agent` | yes |
| `app_store` | `userland/capsule_app_store` | CORE_EXEC, IPC, MEMORY, GRAPHICS_DISPLAY_QUERY, GRAPHICS_SURFACE_CREATE, APP_INSTALL | DEBUG | `service:4940:app.store` | no |
| `attack` | `userland/capsule_attack` | CORE_EXEC, IPC, MEMORY, DEBUG | none | `service:4954:test.attack` | yes |
| `attest` | `userland/capsule_attest` | CORE_EXEC, IPC, MEMORY, ATTEST_READ | none | `service:4444:attest` | no |
| `audio` | `userland/capsule_audio` | IPC, MEMORY | DEBUG | `service:4872:audio.server` | no |
| `audio_player` | `userland/capsule_audio_player` | CORE_EXEC, NETWORK, IPC, MEMORY, CRYPTO, FILE_SYSTEM, GRAPHICS_DISPLAY_QUERY, GRAPHICS_SURFACE_CREATE | DEBUG | `service:4870:app.audio_player` | no |
| `boot-splash` | `userland/capsule_boot_splash` | IPC, MEMORY, GRAPHICS_SURFACE_CREATE | DEBUG | `service:4796:app.boot_splash` | no |
| `browser` | `userland/capsule_browser` | CORE_EXEC, NETWORK, IPC, MEMORY, CRYPTO, FILE_SYSTEM, GRAPHICS_DISPLAY_QUERY, GRAPHICS_SURFACE_CREATE | DEBUG | `service:4760:app.browser` | no |
| `calculator` | `userland/capsule_calculator` | CORE_EXEC, IPC, MEMORY, GRAPHICS_DISPLAY_QUERY, GRAPHICS_SURFACE_CREATE | DEBUG | `service:4720:app.calculator` | no |
| `cc-test` | `userland/capsule_cc_test` | CORE_EXEC, IPC, MEMORY, FILE_SYSTEM | DEBUG | `service:5262:tool.cc-test` | yes |
| `city` | `userland/capsule_city` | CORE_EXEC, NETWORK, IPC, MEMORY, FILE_SYSTEM, GRAPHICS_DISPLAY_QUERY, GRAPHICS_SURFACE_CREATE, ATTEST_READ | DEBUG | `service:5230:app.city` | yes |
| `clipboard` | `userland/capsule_clipboard` | IPC, MEMORY | none | `service:4414:clipboard` | no |
| `clock` | `userland/capsule_clock` | CORE_EXEC, IPC, MEMORY, GRAPHICS_DISPLAY_QUERY, GRAPHICS_SURFACE_CREATE, TIME_SET | DEBUG | `service:4730:app.clock` | no |
| `compositor` | `userland/compositor` | IPC, MEMORY, GRAPHICS_DISPLAY_QUERY, GRAPHICS_SURFACE_CREATE, GRAPHICS_SURFACE_MAP, GRAPHICS_PRESENT | DEBUG | `service:4310:compositor` | no |
| `cpython` | `userland/capsule_cpython` | CORE_EXEC, NETWORK, IPC, MEMORY, FILE_SYSTEM | DEBUG | `service:5212:tool.cpython` | no |
| `crypto` | `userland/capsule_crypto` | IPC, MEMORY | none | `service:4102:crypto_pool` | no |
| `csview` | `userland/capsule_csview` | CORE_EXEC, IPC, MEMORY, FILE_SYSTEM | none | `service:4914:tool.csview` | no |
| `desktop-shell` | `userland/capsule_desktop_shell` | CORE_EXEC, NETWORK, IPC, MEMORY, FILE_SYSTEM, GRAPHICS_SURFACE_CREATE, SPAWN_WINDOW, KEYRING | DEBUG | `service:4410:desktop_shell` | no |
| `dotenv-linter` | `userland/capsule_dotenv-linter` | CORE_EXEC, IPC, MEMORY, FILE_SYSTEM | none | `service:4902:tool.dotenv-linter` | no |
| `driver-ac97` | `userland/capsule_driver_ac97` | IPC, MEMORY, DEVICE_ENUM, DRIVER, DMA, PIO | DEBUG | `service:4282:driver.ac97_0` | no |
| `driver-ahci` | `userland/capsule_driver_ahci` | IPC, MEMORY, DEVICE_ENUM, DRIVER, MMIO, IRQ, DMA | DEBUG | `service:4216:driver.ahci0` | no |
| `driver-apple-hid` | `userland/capsule_driver_apple_hid` | IPC, MEMORY, INPUT_SOURCE | DEBUG | `service:4556:driver.apple_hid0` | yes |
| `driver-ax88179` | `userland/capsule_driver_ax88179` | IPC, MEMORY | DEBUG | `service:4256:driver.ax88179_0` | no |
| `driver-bga` | `userland/capsule_driver_bga` | IPC, MEMORY, GRAPHICS_SURFACE_CREATE, DEVICE_ENUM, DRIVER, MMIO | DEBUG | `service:4240:driver.bga0` | no |
| `driver-bt-usb` | `userland/capsule_driver_bt_usb` | IPC, MEMORY, CRYPTO, DEVICE_ENUM, INPUT_SOURCE, KEYRING | DEBUG | `service:4342:driver.bt_usb0` | no |
| `driver-buslogic` | `userland/capsule_driver_buslogic` | CORE_EXEC, IPC, MEMORY, DEVICE_ENUM, DRIVER, DMA, PIO | DEBUG | `service:4296:driver.buslogic0` | no |
| `driver-ccid` | `userland/capsule_driver_ccid` | IPC, MEMORY | DEBUG | `service:4524:driver.ccid0` | no |
| `driver-cdc-acm` | `userland/capsule_driver_cdc_acm` | IPC, MEMORY | DEBUG | `service:4522:driver.cdc_acm0` | no |
| `driver-cdc-ecm` | `userland/capsule_driver_cdc_ecm` | IPC, MEMORY | DEBUG | `service:4250:driver.cdc_ecm0` | no |
| `driver-cdc-ncm` | `userland/capsule_driver_cdc_ncm` | IPC, MEMORY | DEBUG | `service:4252:driver.cdc_ncm0` | no |
| `driver-e1000` | `userland/capsule_driver_e1000` | IPC, MEMORY, DEVICE_ENUM, DRIVER, MMIO, DMA | DEBUG | `service:4210:driver.e1000_0` | no |
| `driver-e1000e` | `userland/capsule_driver_e1000e` | IPC, MEMORY, DEVICE_ENUM, DRIVER, MMIO, DMA | DEBUG | `service:4270:driver.e1000e_0` | no |
| `driver-ehci` | `userland/capsule_driver_ehci` | IPC, MEMORY, DEVICE_ENUM, DRIVER, MMIO, DMA | DEBUG | `service:4512:driver.ehci0` | no |
| `driver-fido` | `userland/capsule_driver_fido` | IPC, MEMORY | DEBUG | `service:4526:driver.fido0` | no |
| `driver-hda` | `userland/capsule_driver_hda` | IPC, MEMORY, DEVICE_ENUM, DRIVER, MMIO, IRQ, DMA | DEBUG | `service:4218:driver.hda0` | no |
| `driver-i2c-hid` | `userland/capsule_driver_i2c_hid` | IPC, MEMORY, INPUT_SOURCE | DEBUG | `service:4232:driver.i2c_hid0` | no |
| `driver-i2c-pci` | `userland/capsule_driver_i2c_pci` | IPC, MEMORY, DEVICE_ENUM, DRIVER, MMIO | DEBUG | `service:4230:driver.i2c_pci0` | no |
| `driver-igb` | `userland/capsule_driver_igb` | IPC, MEMORY, DEVICE_ENUM, DRIVER, MMIO, DMA | DEBUG | `service:4242:driver.igb_0` | no |
| `driver-igc` | `userland/capsule_driver_igc` | IPC, MEMORY, DEVICE_ENUM, DRIVER, MMIO, DMA | DEBUG | `service:4272:driver.igc_0` | no |
| `driver-intel-display` | `userland/capsule_driver_intel_display` | IPC, MEMORY, GRAPHICS_SURFACE_CREATE, GRAPHICS_SURFACE_MAP, DEVICE_ENUM, DRIVER, MMIO, IRQ, DMA | DEBUG | `service:4574:driver.intel_display0` | no |
| `driver-iwlwifi` | `userland/capsule_driver_iwlwifi` | IPC, MEMORY, DEVICE_ENUM, DRIVER, MMIO, IRQ, DMA | DEBUG | `service:4228:driver.iwlwifi0` | no |
| `driver-ixgbe` | `userland/capsule_driver_ixgbe` | IPC, MEMORY, DEVICE_ENUM, DRIVER, MMIO, DMA | DEBUG | `service:4248:driver.ixgbe_0` | no |
| `driver-mpt` | `userland/capsule_driver_mpt` | CORE_EXEC, IPC, MEMORY, DEVICE_ENUM, DRIVER, MMIO, DMA | DEBUG | `service:4298:driver.mpt0` | no |
| `driver-mt7921` | `userland/capsule_driver_mt7921` | IPC, MEMORY, DEVICE_ENUM, DRIVER, MMIO, DMA | DEBUG | `service:4266:driver.mt7921e0` | no |
| `driver-netvsc` | `userland/capsule_driver_netvsc` | IPC, MEMORY, DEVICE_ENUM, DRIVER, DMA | DEBUG | `service:4306:driver.netvsc0` | no |
| `driver-nvme` | `userland/capsule_driver_nvme` | IPC, MEMORY, DEVICE_ENUM, DRIVER, MMIO, IRQ, DMA | DEBUG | `service:4220:driver.nvme0` | no |
| `driver-ohci` | `userland/capsule_driver_ohci` | IPC, MEMORY, DEVICE_ENUM, DRIVER, MMIO, DMA | DEBUG | `service:4510:driver.ohci0` | no |
| `driver-pcnet` | `userland/capsule_driver_pcnet` | IPC, MEMORY, DEVICE_ENUM, DRIVER, MMIO, DMA | DEBUG | `service:4274:driver.pcnet0` | no |
| `driver-piix-ide` | `userland/capsule_driver_piix_ide` | CORE_EXEC, IPC, MEMORY, DEVICE_ENUM, DRIVER, DMA, PIO | DEBUG | `service:4288:driver.piix_ide0` | no |
| `driver-ps2-input` | `userland/capsule_driver_ps2_input` | IPC, MEMORY, DEVICE_ENUM, DRIVER, IRQ, PIO, INPUT_SOURCE | DEBUG | `service:4208:driver.ps2_kbd0` | no |
| `driver-pvscsi` | `userland/capsule_driver_pvscsi` | CORE_EXEC, IPC, MEMORY, DEVICE_ENUM, DRIVER, MMIO, DMA | DEBUG | `service:4294:driver.pvscsi0` | no |
| `driver-rndis` | `userland/capsule_driver_rndis` | IPC, MEMORY | DEBUG | `service:4254:driver.rndis0` | no |
| `driver-rtl8139` | `userland/capsule_driver_rtl8139` | IPC, MEMORY, DEVICE_ENUM, DRIVER, DMA, PIO | DEBUG | `service:4212:driver.rtl8139_0` | no |
| `driver-rtl8153` | `userland/capsule_driver_rtl8153` | IPC, MEMORY | DEBUG | `service:4258:driver.rtl8153_0` | no |
| `driver-rtl8169` | `userland/capsule_driver_rtl8169` | IPC, MEMORY, DEVICE_ENUM, DRIVER, MMIO, DMA | DEBUG | `service:4214:driver.rtl8169_0` | no |
| `driver-rtl8821ce` | `userland/capsule_driver_rtl8821ce` | IPC, MEMORY, DEVICE_ENUM, DRIVER, MMIO, DMA | DEBUG | `service:4234:driver.rtl8821ce0` | no |
| `driver-rtl8822ce` | `userland/capsule_driver_rtl8822ce` | IPC, MEMORY, DEVICE_ENUM, DRIVER, MMIO, DMA | DEBUG | `service:4264:driver.rtl8822ce0` | no |
| `driver-rtl8852be` | `userland/capsule_driver_rtl8852be` | IPC, MEMORY, DEVICE_ENUM, DRIVER, MMIO, DMA | DEBUG | `service:4268:driver.rtl8852be0` | no |
| `driver-sdhci` | `userland/capsule_driver_sdhci` | IPC, MEMORY, DEVICE_ENUM, DRIVER, MMIO, DMA | DEBUG | `service:4260:driver.sdhci0` | no |
| `driver-smbus` | `userland/capsule_driver_smbus` | IPC, MEMORY, DEVICE_ENUM, DRIVER, PIO | DEBUG | `service:4244:driver.smbus0` | no |
| `driver-spi` | `userland/capsule_driver_spi` | IPC, MEMORY, DEVICE_ENUM, DRIVER, MMIO | DEBUG | `service:4528:driver.spi0` | no |
| `driver-spi-hid` | `userland/capsule_driver_spi_hid` | IPC, MEMORY, INPUT_SOURCE | DEBUG | `service:4534:driver.spi_hid0` | no |
| `driver-storvsc` | `userland/capsule_driver_storvsc` | CORE_EXEC, IPC, MEMORY, DEVICE_ENUM, DRIVER, DMA | DEBUG | `service:4304:driver.storvsc0` | no |
| `driver-tulip` | `userland/capsule_driver_tulip` | IPC, MEMORY, DEVICE_ENUM, DRIVER, MMIO, DMA | DEBUG | `service:4286:driver.tulip0` | no |
| `driver-ufs` | `userland/capsule_driver_ufs` | IPC, MEMORY, DEVICE_ENUM, DRIVER, MMIO, DMA | DEBUG | `service:4238:driver.ufs0` | no |
| `driver-uhci` | `userland/capsule_driver_uhci` | IPC, MEMORY, DEVICE_ENUM, DRIVER, DMA, PIO | DEBUG | `service:4508:driver.uhci0` | no |
| `driver-usb-audio` | `userland/capsule_driver_usb_audio` | IPC, MEMORY | DEBUG | `service:4246:driver.usb_audio0` | no |
| `driver-usb-hid` | `userland/capsule_driver_usb_hid` | IPC, MEMORY, INPUT_SOURCE | DEBUG | `service:4222:driver.usb_hid0` | no |
| `driver-usb-hub` | `userland/capsule_driver_usb_hub` | IPC, MEMORY | DEBUG | `service:4516:driver.usb_hub0` | no |
| `driver-usb-mic` | `userland/capsule_driver_usb_mic` | IPC, MEMORY | DEBUG | `service:4520:driver.usb_mic0` | no |
| `driver-usb-msc` | `userland/capsule_driver_usb_msc` | CORE_EXEC, IPC, MEMORY | none | `service:4224:driver.usb_msc0` | no |
| `driver-uvc` | `userland/capsule_driver_uvc` | IPC, MEMORY | DEBUG | `service:4518:driver.uvc0` | no |
| `driver-virtio-blk` | `userland/capsule_driver_virtio_blk` | CORE_EXEC, IPC, MEMORY, DEVICE_ENUM, DRIVER, MMIO, IRQ, DMA, PIO | DEBUG | `service:4202:driver.virtio_blk0` | no |
| `driver-virtio-gpu` | `userland/capsule_driver_virtio_gpu` | IPC, MEMORY, GRAPHICS_SURFACE_CREATE, DEVICE_ENUM, DRIVER, MMIO, DMA | DEBUG | `service:4226:driver.virtio_gpu0` | no |
| `driver-virtio-input` | `userland/capsule_driver_virtio_input` | IPC, MEMORY, DEVICE_ENUM, DRIVER, MMIO, DMA, INPUT_SOURCE | DEBUG | `service:4278:driver.virtio_input0` | no |
| `driver-virtio-net` | `userland/capsule_driver_virtio_net` | IPC, MEMORY, DEVICE_ENUM, DRIVER, MMIO, DMA, PIO | DEBUG | `service:4204:driver.virtio_net0` | no |
| `driver-virtio-rng` | `userland/capsule_driver_virtio_rng` | IPC, MEMORY, DEVICE_ENUM, DRIVER, MMIO, DMA, PIO | DEBUG | `service:4200:driver.virtio_rng` | no |
| `driver-virtio-scsi` | `userland/capsule_driver_virtio_scsi` | CORE_EXEC, IPC, MEMORY, DEVICE_ENUM, DRIVER, MMIO, DMA | DEBUG | `service:4292:driver.virtio_scsi0` | no |
| `driver-vmbus` | `userland/capsule_driver_vmbus` | IPC, MEMORY, DEVICE_ENUM, DRIVER, DMA | DEBUG | `service:4302:driver.vmbus0` | no |
| `driver-vmmdev` | `userland/capsule_driver_vmmdev` | IPC, MEMORY, DEVICE_ENUM, DRIVER, MMIO, DMA, PIO, INPUT_SOURCE | DEBUG | `service:4284:driver.vmmdev0` | no |
| `driver-vmmouse` | `userland/capsule_driver_vmmouse` | IPC, MEMORY, PIO, INPUT_SOURCE | DEBUG | `service:4300:driver.vmmouse0` | no |
| `driver-vmware-svga` | `userland/capsule_driver_vmware_svga` | IPC, MEMORY, GRAPHICS_SURFACE_CREATE, DEVICE_ENUM, DRIVER, MMIO, PIO | DEBUG | `service:4280:driver.vmware_svga0` | no |
| `driver-vmxnet3` | `userland/capsule_driver_vmxnet3` | IPC, MEMORY, DEVICE_ENUM, DRIVER, MMIO, DMA | DEBUG | `service:4276:driver.vmxnet3_0` | no |
| `driver-xhci` | `userland/capsule_driver_xhci` | IPC, MEMORY, DEVICE_ENUM, DRIVER, MMIO, IRQ, DMA | DEBUG | `service:4206:driver.xhci0` | no |
| `drives` | `userland/capsule_drives` | IPC, MEMORY | none | `service:4456:drives` | yes |
