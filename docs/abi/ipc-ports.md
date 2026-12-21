# IPC: well-known service ports

Part of [IPC](ipc.md).

## Well-known service ports

These are the service endpoints declared in `userland/*/Capsule.mk`, each with the capsule that serves it and its reply port; the Port and Reply port cells link the `CAPSULE_SERVICE_ENDPOINT` and `CAPSULE_REPLY_ENDPOINT` lines that declare them. `capsule_ports` reads the same lines ([`scripts/capsule_port_sources.py:41`](../../scripts/capsule_port_sources.py#L41 "capsule_ports")), and `clashes` in `scripts/check_capsule_ports.py` reports any port two owners declare ([`scripts/check_capsule_ports.py:34`](../../scripts/check_capsule_ports.py#L34 "clashes")); run on 2026-12-21 it found 694 ports declared and none shared. The table lists declarations; it does not say which capsules a given image carries. The further names a capsule gives in `CAPSULE_INSTANCE_ENDPOINTS` (window instances, second and later drives, the Linux terminals) and the ports of Linux guests are left out, apart from `power.off`.

| Port | Service | Reply port | Capsule |
|---|---|---|---|
| [4096](../../userland/capsule_ramfs/Capsule.mk#L14 "service:4096") | `ramfs` | [4097](../../userland/capsule_ramfs/Capsule.mk#L15 "reply:4097") | `capsule_ramfs` |
| [4098](../../userland/capsule_keyring/Capsule.mk#L17 "service:4098") | `keyring` | [4099](../../userland/capsule_keyring/Capsule.mk#L18 "reply:4099") | `capsule_keyring` |
| [4100](../../userland/capsule_entropy/Capsule.mk#L14 "service:4100") | `entropy_pool` | [4101](../../userland/capsule_entropy/Capsule.mk#L15 "reply:4101") | `capsule_entropy` |
| [4102](../../userland/capsule_crypto/Capsule.mk#L13 "service:4102") | `crypto_pool` | [4103](../../userland/capsule_crypto/Capsule.mk#L14 "reply:4103") | `capsule_crypto` |
| [4104](../../userland/capsule_vfs/Capsule.mk#L13 "service:4104") | `vfs_pool` | [4105](../../userland/capsule_vfs/Capsule.mk#L14 "reply:4105") | `capsule_vfs` |
| [4106](../../userland/capsule_market/Capsule.mk#L13 "service:4106") | `market.index` | [4107](../../userland/capsule_market/Capsule.mk#L14 "reply:4107") | `capsule_market` |
| [4108](../../userland/capsule_policy/Capsule.mk#L12 "service:4108") | `policy` | [4109](../../userland/capsule_policy/Capsule.mk#L13 "reply:4109") | `capsule_policy` |
| [4110](../../userland/capsule_wallpaper_catalog/Capsule.mk#L11 "service:4110") | `wallpaper_catalog` | [4111](../../userland/capsule_wallpaper_catalog/Capsule.mk#L12 "reply:4111") | `capsule_wallpaper_catalog` |
| [4112](../../userland/capsule_installer/Capsule.mk#L14 "service:4112") | `installer` | [4113](../../userland/capsule_installer/Capsule.mk#L15 "reply:4113") | `capsule_installer` |
| [4114](../../userland/capsule_payment/Capsule.mk#L20 "service:4114") | `payment` | [4115](../../userland/capsule_payment/Capsule.mk#L21 "reply:4115") | `capsule_payment` |
| [4200](../../userland/capsule_driver_virtio_rng/Capsule.mk#L13 "service:4200") | `driver.virtio_rng` | [4201](../../userland/capsule_driver_virtio_rng/Capsule.mk#L14 "reply:4201") | `capsule_driver_virtio_rng` |
| [4202](../../userland/capsule_driver_virtio_blk/Capsule.mk#L14 "service:4202") | `driver.virtio_blk0` | [4203](../../userland/capsule_driver_virtio_blk/Capsule.mk#L15 "reply:4203") | `capsule_driver_virtio_blk` |
| [4204](../../userland/capsule_driver_virtio_net/Capsule.mk#L15 "service:4204") | `driver.virtio_net0` | [4205](../../userland/capsule_driver_virtio_net/Capsule.mk#L16 "reply:4205") | `capsule_driver_virtio_net` |
| [4206](../../userland/capsule_driver_xhci/Capsule.mk#L14 "service:4206") | `driver.xhci0` | [4207](../../userland/capsule_driver_xhci/Capsule.mk#L15 "reply:4207") | `capsule_driver_xhci` |
| [4208](../../userland/capsule_driver_ps2_input/Capsule.mk#L14 "service:4208") | `driver.ps2_kbd0` | [4209](../../userland/capsule_driver_ps2_input/Capsule.mk#L15 "reply:4209") | `capsule_driver_ps2_input` |
| [4210](../../userland/capsule_driver_e1000/Capsule.mk#L17 "service:4210") | `driver.e1000_0` | [4211](../../userland/capsule_driver_e1000/Capsule.mk#L18 "reply:4211") | `capsule_driver_e1000` |
| [4212](../../userland/capsule_driver_rtl8139/Capsule.mk#L13 "service:4212") | `driver.rtl8139_0` | [4213](../../userland/capsule_driver_rtl8139/Capsule.mk#L14 "reply:4213") | `capsule_driver_rtl8139` |
| [4214](../../userland/capsule_driver_rtl8169/Capsule.mk#L13 "service:4214") | `driver.rtl8169_0` | [4215](../../userland/capsule_driver_rtl8169/Capsule.mk#L14 "reply:4215") | `capsule_driver_rtl8169` |
| [4216](../../userland/capsule_driver_ahci/Capsule.mk#L14 "service:4216") | `driver.ahci0` | [4217](../../userland/capsule_driver_ahci/Capsule.mk#L15 "reply:4217") | `capsule_driver_ahci` |
| [4218](../../userland/capsule_driver_hda/Capsule.mk#L15 "service:4218") | `driver.hda0` | [4219](../../userland/capsule_driver_hda/Capsule.mk#L16 "reply:4219") | `capsule_driver_hda` |
| [4220](../../userland/capsule_driver_nvme/Capsule.mk#L13 "service:4220") | `driver.nvme0` | [4221](../../userland/capsule_driver_nvme/Capsule.mk#L14 "reply:4221") | `capsule_driver_nvme` |
| [4222](../../userland/capsule_driver_usb_hid/Capsule.mk#L13 "service:4222") | `driver.usb_hid0` | [4223](../../userland/capsule_driver_usb_hid/Capsule.mk#L14 "reply:4223") | `capsule_driver_usb_hid` |
| [4224](../../userland/capsule_driver_usb_msc/Capsule.mk#L13 "service:4224") | `driver.usb_msc0` | [4225](../../userland/capsule_driver_usb_msc/Capsule.mk#L14 "reply:4225") | `capsule_driver_usb_msc` |
| [4226](../../userland/capsule_driver_virtio_gpu/Capsule.mk#L15 "service:4226") | `driver.virtio_gpu0` | [4227](../../userland/capsule_driver_virtio_gpu/Capsule.mk#L16 "reply:4227") | `capsule_driver_virtio_gpu` |
| [4228](../../userland/capsule_driver_iwlwifi/Capsule.mk#L14 "service:4228") | `driver.iwlwifi0` | [4229](../../userland/capsule_driver_iwlwifi/Capsule.mk#L15 "reply:4229") | `capsule_driver_iwlwifi` |
| [4230](../../userland/capsule_driver_i2c_pci/Capsule.mk#L14 "service:4230") | `driver.i2c_pci0` | [4231](../../userland/capsule_driver_i2c_pci/Capsule.mk#L15 "reply:4231") | `capsule_driver_i2c_pci` |
| [4232](../../userland/capsule_driver_i2c_hid/Capsule.mk#L12 "service:4232") | `driver.i2c_hid0` | [4233](../../userland/capsule_driver_i2c_hid/Capsule.mk#L13 "reply:4233") | `capsule_driver_i2c_hid` |
| [4234](../../userland/capsule_driver_rtl8821ce/Capsule.mk#L15 "service:4234") | `driver.rtl8821ce0` | [4235](../../userland/capsule_driver_rtl8821ce/Capsule.mk#L16 "reply:4235") | `capsule_driver_rtl8821ce` |
| [4236](../../userland/capsule_driver_gpio/Capsule.mk#L13 "service:4236") | `driver.gpio0` | [4237](../../userland/capsule_driver_gpio/Capsule.mk#L14 "reply:4237") | `capsule_driver_gpio` |
| [4238](../../userland/capsule_driver_ufs/Capsule.mk#L15 "service:4238") | `driver.ufs0` | [4239](../../userland/capsule_driver_ufs/Capsule.mk#L16 "reply:4239") | `capsule_driver_ufs` |
| [4240](../../userland/capsule_driver_bga/Capsule.mk#L15 "service:4240") | `driver.bga0` | [4241](../../userland/capsule_driver_bga/Capsule.mk#L16 "reply:4241") | `capsule_driver_bga` |
| [4242](../../userland/capsule_driver_igb/Capsule.mk#L17 "service:4242") | `driver.igb_0` | [4243](../../userland/capsule_driver_igb/Capsule.mk#L18 "reply:4243") | `capsule_driver_igb` |
| [4244](../../userland/capsule_driver_smbus/Capsule.mk#L13 "service:4244") | `driver.smbus0` | [4245](../../userland/capsule_driver_smbus/Capsule.mk#L14 "reply:4245") | `capsule_driver_smbus` |
| [4246](../../userland/capsule_driver_usb_audio/Capsule.mk#L14 "service:4246") | `driver.usb_audio0` | [4247](../../userland/capsule_driver_usb_audio/Capsule.mk#L15 "reply:4247") | `capsule_driver_usb_audio` |
| [4248](../../userland/capsule_driver_ixgbe/Capsule.mk#L16 "service:4248") | `driver.ixgbe_0` | [4249](../../userland/capsule_driver_ixgbe/Capsule.mk#L17 "reply:4249") | `capsule_driver_ixgbe` |
| [4250](../../userland/capsule_driver_cdc_ecm/Capsule.mk#L13 "service:4250") | `driver.cdc_ecm0` | [4251](../../userland/capsule_driver_cdc_ecm/Capsule.mk#L14 "reply:4251") | `capsule_driver_cdc_ecm` |
| [4252](../../userland/capsule_driver_cdc_ncm/Capsule.mk#L13 "service:4252") | `driver.cdc_ncm0` | [4253](../../userland/capsule_driver_cdc_ncm/Capsule.mk#L14 "reply:4253") | `capsule_driver_cdc_ncm` |
| [4254](../../userland/capsule_driver_rndis/Capsule.mk#L13 "service:4254") | `driver.rndis0` | [4255](../../userland/capsule_driver_rndis/Capsule.mk#L14 "reply:4255") | `capsule_driver_rndis` |
| [4256](../../userland/capsule_driver_ax88179/Capsule.mk#L13 "service:4256") | `driver.ax88179_0` | [4257](../../userland/capsule_driver_ax88179/Capsule.mk#L14 "reply:4257") | `capsule_driver_ax88179` |
| [4258](../../userland/capsule_driver_rtl8153/Capsule.mk#L13 "service:4258") | `driver.rtl8153_0` | [4259](../../userland/capsule_driver_rtl8153/Capsule.mk#L14 "reply:4259") | `capsule_driver_rtl8153` |
| [4260](../../userland/capsule_driver_sdhci/Capsule.mk#L13 "service:4260") | `driver.sdhci0` | [4261](../../userland/capsule_driver_sdhci/Capsule.mk#L14 "reply:4261") | `capsule_driver_sdhci` |
| [4264](../../userland/capsule_driver_rtl8822ce/Capsule.mk#L15 "service:4264") | `driver.rtl8822ce0` | [4265](../../userland/capsule_driver_rtl8822ce/Capsule.mk#L16 "reply:4265") | `capsule_driver_rtl8822ce` |
| [4266](../../userland/capsule_driver_mt7921/Capsule.mk#L18 "service:4266") | `driver.mt7921e0` | [4267](../../userland/capsule_driver_mt7921/Capsule.mk#L19 "reply:4267") | `capsule_driver_mt7921` |
| [4268](../../userland/capsule_driver_rtl8852be/Capsule.mk#L15 "service:4268") | `driver.rtl8852be0` | [4269](../../userland/capsule_driver_rtl8852be/Capsule.mk#L16 "reply:4269") | `capsule_driver_rtl8852be` |
| [4270](../../userland/capsule_driver_e1000e/Capsule.mk#L16 "service:4270") | `driver.e1000e_0` | [4271](../../userland/capsule_driver_e1000e/Capsule.mk#L17 "reply:4271") | `capsule_driver_e1000e` |
| [4272](../../userland/capsule_driver_igc/Capsule.mk#L16 "service:4272") | `driver.igc_0` | [4273](../../userland/capsule_driver_igc/Capsule.mk#L17 "reply:4273") | `capsule_driver_igc` |
| [4274](../../userland/capsule_driver_pcnet/Capsule.mk#L15 "service:4274") | `driver.pcnet0` | [4275](../../userland/capsule_driver_pcnet/Capsule.mk#L16 "reply:4275") | `capsule_driver_pcnet` |
| [4276](../../userland/capsule_driver_vmxnet3/Capsule.mk#L15 "service:4276") | `driver.vmxnet3_0` | [4277](../../userland/capsule_driver_vmxnet3/Capsule.mk#L16 "reply:4277") | `capsule_driver_vmxnet3` |
| [4278](../../userland/capsule_driver_virtio_input/Capsule.mk#L13 "service:4278") | `driver.virtio_input0` | [4279](../../userland/capsule_driver_virtio_input/Capsule.mk#L14 "reply:4279") | `capsule_driver_virtio_input` |
| [4280](../../userland/capsule_driver_vmware_svga/Capsule.mk#L13 "service:4280") | `driver.vmware_svga0` | [4281](../../userland/capsule_driver_vmware_svga/Capsule.mk#L14 "reply:4281") | `capsule_driver_vmware_svga` |
| [4282](../../userland/capsule_driver_ac97/Capsule.mk#L14 "service:4282") | `driver.ac97_0` | [4283](../../userland/capsule_driver_ac97/Capsule.mk#L15 "reply:4283") | `capsule_driver_ac97` |
| [4284](../../userland/capsule_driver_vmmdev/Capsule.mk#L13 "service:4284") | `driver.vmmdev0` | [4285](../../userland/capsule_driver_vmmdev/Capsule.mk#L14 "reply:4285") | `capsule_driver_vmmdev` |
| [4286](../../userland/capsule_driver_tulip/Capsule.mk#L13 "service:4286") | `driver.tulip0` | [4287](../../userland/capsule_driver_tulip/Capsule.mk#L14 "reply:4287") | `capsule_driver_tulip` |
| [4288](../../userland/capsule_driver_piix_ide/Capsule.mk#L15 "service:4288") | `driver.piix_ide0` | [4289](../../userland/capsule_driver_piix_ide/Capsule.mk#L16 "reply:4289") | `capsule_driver_piix_ide` |
| [4290](../../userland/capsule_driver_rtsx/Capsule.mk#L16 "service:4290") | `driver.rtsx0` | [4291](../../userland/capsule_driver_rtsx/Capsule.mk#L17 "reply:4291") | `capsule_driver_rtsx` |
| [4292](../../userland/capsule_driver_virtio_scsi/Capsule.mk#L15 "service:4292") | `driver.virtio_scsi0` | [4293](../../userland/capsule_driver_virtio_scsi/Capsule.mk#L16 "reply:4293") | `capsule_driver_virtio_scsi` |
| [4294](../../userland/capsule_driver_pvscsi/Capsule.mk#L15 "service:4294") | `driver.pvscsi0` | [4295](../../userland/capsule_driver_pvscsi/Capsule.mk#L16 "reply:4295") | `capsule_driver_pvscsi` |
| [4296](../../userland/capsule_driver_buslogic/Capsule.mk#L16 "service:4296") | `driver.buslogic0` | [4297](../../userland/capsule_driver_buslogic/Capsule.mk#L17 "reply:4297") | `capsule_driver_buslogic` |
| [4298](../../userland/capsule_driver_mpt/Capsule.mk#L17 "service:4298") | `driver.mpt0` | [4299](../../userland/capsule_driver_mpt/Capsule.mk#L18 "reply:4299") | `capsule_driver_mpt` |
| [4300](../../userland/capsule_driver_vmmouse/Capsule.mk#L14 "service:4300") | `driver.vmmouse0` | [4301](../../userland/capsule_driver_vmmouse/Capsule.mk#L15 "reply:4301") | `capsule_driver_vmmouse` |
| [4302](../../userland/capsule_driver_vmbus/Capsule.mk#L15 "service:4302") | `driver.vmbus0` | [4303](../../userland/capsule_driver_vmbus/Capsule.mk#L16 "reply:4303") | `capsule_driver_vmbus` |
| [4304](../../userland/capsule_driver_storvsc/Capsule.mk#L15 "service:4304") | `driver.storvsc0` | [4305](../../userland/capsule_driver_storvsc/Capsule.mk#L16 "reply:4305") | `capsule_driver_storvsc` |
| [4306](../../userland/capsule_driver_netvsc/Capsule.mk#L15 "service:4306") | `driver.netvsc0` | [4307](../../userland/capsule_driver_netvsc/Capsule.mk#L16 "reply:4307") | `capsule_driver_netvsc` |
