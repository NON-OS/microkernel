# Standard image inventory: the driver capsules

This page lists the 52 hardware driver capsules of the standard profile, with the columns the index page defines.

## Driver capsules

| component | dir | LOC | unsafe | no SAFETY | path-dep LOC | caps ceiling | unproven caps |
|---|---|---:|---:|---:|---:|---|---|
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
