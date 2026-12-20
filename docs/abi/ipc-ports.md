# IPC: well-known service ports

Part of [IPC](ipc.md).

## Well-known service ports

These are the service endpoints declared in `userland/*/Capsule.mk`, each with the capsule that serves it and its reply port. `capsule_ports` in `scripts/capsule_port_sources.py` reads the same lines (`scripts/capsule_port_sources.py`, `def capsule_ports`), and `scripts/check_capsule_ports.py` finds no port declared twice on 2026-12-20. The table lists declarations; it does not say which capsules a given image carries. Window instance endpoints and the ports of Linux guests are left out.

| Port | Service | Reply port | Capsule |
|---|---|---|---|
| 4096 | `ramfs` | 4097 | `capsule_ramfs` |
| 4098 | `keyring` | 4099 | `capsule_keyring` |
| 4100 | `entropy_pool` | 4101 | `capsule_entropy` |
| 4102 | `crypto_pool` | 4103 | `capsule_crypto` |
| 4104 | `vfs_pool` | 4105 | `capsule_vfs` |
| 4106 | `market.index` | 4107 | `capsule_market` |
| 4108 | `policy` | 4109 | `capsule_policy` |
| 4110 | `wallpaper_catalog` | 4111 | `capsule_wallpaper_catalog` |
| 4112 | `installer` | 4113 | `capsule_installer` |
| 4114 | `payment` | 4115 | `capsule_payment` |
| 4200 | `driver.virtio_rng` | 4201 | `capsule_driver_virtio_rng` |
| 4202 | `driver.virtio_blk0` | 4203 | `capsule_driver_virtio_blk` |
| 4204 | `driver.virtio_net0` | 4205 | `capsule_driver_virtio_net` |
| 4206 | `driver.xhci0` | 4207 | `capsule_driver_xhci` |
| 4208 | `driver.ps2_kbd0` | 4209 | `capsule_driver_ps2_input` |
| 4210 | `driver.e1000_0` | 4211 | `capsule_driver_e1000` |
| 4212 | `driver.rtl8139_0` | 4213 | `capsule_driver_rtl8139` |
| 4214 | `driver.rtl8169_0` | 4215 | `capsule_driver_rtl8169` |
| 4216 | `driver.ahci0` | 4217 | `capsule_driver_ahci` |
| 4218 | `driver.hda0` | 4219 | `capsule_driver_hda` |
| 4220 | `driver.nvme0` | 4221 | `capsule_driver_nvme` |
| 4222 | `driver.usb_hid0` | 4223 | `capsule_driver_usb_hid` |
| 4224 | `driver.usb_msc0` | 4225 | `capsule_driver_usb_msc` |
| 4226 | `driver.virtio_gpu0` | 4227 | `capsule_driver_virtio_gpu` |
| 4228 | `driver.iwlwifi0` | 4229 | `capsule_driver_iwlwifi` |
| 4230 | `driver.i2c_pci0` | 4231 | `capsule_driver_i2c_pci` |
| 4232 | `driver.i2c_hid0` | 4233 | `capsule_driver_i2c_hid` |
| 4234 | `driver.rtl8821ce0` | 4235 | `capsule_driver_rtl8821ce` |
| 4236 | `driver.gpio0` | 4237 | `capsule_driver_gpio` |
| 4238 | `driver.ufs0` | 4239 | `capsule_driver_ufs` |
| 4240 | `driver.bga0` | 4241 | `capsule_driver_bga` |
| 4242 | `driver.igb_0` | 4243 | `capsule_driver_igb` |
| 4244 | `driver.smbus0` | 4245 | `capsule_driver_smbus` |
| 4246 | `driver.usb_audio0` | 4247 | `capsule_driver_usb_audio` |
| 4248 | `driver.ixgbe_0` | 4249 | `capsule_driver_ixgbe` |
| 4250 | `driver.cdc_ecm0` | 4251 | `capsule_driver_cdc_ecm` |
| 4252 | `driver.cdc_ncm0` | 4253 | `capsule_driver_cdc_ncm` |
| 4254 | `driver.rndis0` | 4255 | `capsule_driver_rndis` |
| 4256 | `driver.ax88179_0` | 4257 | `capsule_driver_ax88179` |
| 4258 | `driver.rtl8153_0` | 4259 | `capsule_driver_rtl8153` |
| 4260 | `driver.sdhci0` | 4261 | `capsule_driver_sdhci` |
| 4264 | `driver.rtl8822ce0` | 4265 | `capsule_driver_rtl8822ce` |
| 4266 | `driver.mt7921e0` | 4267 | `capsule_driver_mt7921` |
| 4268 | `driver.rtl8852be0` | 4269 | `capsule_driver_rtl8852be` |
| 4270 | `driver.e1000e_0` | 4271 | `capsule_driver_e1000e` |
| 4272 | `driver.igc_0` | 4273 | `capsule_driver_igc` |
| 4274 | `driver.pcnet0` | 4275 | `capsule_driver_pcnet` |
| 4276 | `driver.vmxnet3_0` | 4277 | `capsule_driver_vmxnet3` |
| 4278 | `driver.virtio_input0` | 4279 | `capsule_driver_virtio_input` |
| 4280 | `driver.vmware_svga0` | 4281 | `capsule_driver_vmware_svga` |
| 4282 | `driver.ac97_0` | 4283 | `capsule_driver_ac97` |
| 4284 | `driver.vmmdev0` | 4285 | `capsule_driver_vmmdev` |
| 4286 | `driver.tulip0` | 4287 | `capsule_driver_tulip` |
| 4288 | `driver.piix_ide0` | 4289 | `capsule_driver_piix_ide` |
| 4290 | `driver.rtsx0` | 4291 | `capsule_driver_rtsx` |
| 4292 | `driver.virtio_scsi0` | 4293 | `capsule_driver_virtio_scsi` |
| 4294 | `driver.pvscsi0` | 4295 | `capsule_driver_pvscsi` |
| 4296 | `driver.buslogic0` | 4297 | `capsule_driver_buslogic` |
| 4298 | `driver.mpt0` | 4299 | `capsule_driver_mpt` |
| 4300 | `driver.vmmouse0` | 4301 | `capsule_driver_vmmouse` |
| 4302 | `driver.vmbus0` | 4303 | `capsule_driver_vmbus` |
| 4304 | `driver.storvsc0` | 4305 | `capsule_driver_storvsc` |
| 4306 | `driver.netvsc0` | 4307 | `capsule_driver_netvsc` |
