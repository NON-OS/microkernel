# MT7921E/MT7922: MediaTek PCIe Wi-Fi (Linux v6.12 mt76/mt7921). Hardware
# authority is brokered DeviceClaim/MMIO/DMA only, polled; the station
# address is drawn with CryptoRandom, which every capsule may call, so no
# Crypto. 802.11 and WPA2/WPA3 run in the linked shared wifi core;
# the net stack stays in the upper network capsules. The firmware of the card is
# not in this capsule: the loader reads the pinned package from the boot
# medium and the driver reads it through MkInstallSource (DeviceEnum) and
# checks the sha256 of each file. Signing, certificate, and manifest rules come
# from the shared capsule macro.

CAPSULE_SLUG             := driver-mt7921
CAPSULE_HANDLE           := driver.mt7921e0
CAPSULE_DOMAIN           := systems.nonos
CAPSULE_DIR              := userland/capsule_driver_mt7921
CAPSULE_BIN_NAME         := driver_mt7921
CAPSULE_FEATURE          := nonos-capsule-driver-mt7921
CAPSULE_NAMESPACE        := systems.nonos.driver.mt7921e0
CAPSULE_SERVICE_ENDPOINT := service:4266:driver.mt7921e0
CAPSULE_REPLY_ENDPOINT   := reply:4267:endpoint.4294967373
# IPC|Memory|Driver|DeviceEnum|Mmio|Dma = 0xB8018
# No Irq: the driver polls its rings and makes no MkIrq* call.
# No Crypto: the station address is drawn with CryptoRandom, which every
# capsule may call, and without entropy the radio stays down rather than use
# the card.
# DeviceEnum (0x8000) also admits MkInstallSource, the read of the firmware package.
CAPSULE_REQUIRED_CAPS    := 0xB8018
# Debug, granted only by a build that compiles `capsule-serial-debug`: the
# kernel mirror folds it in through serial_debug_cap().
CAPSULE_OPTIONAL_CAPS    := 0x100
CAPSULE_KERNEL_MIRROR    := src/hardware/mt7921_capsule

CAPSULE_IPC_PEERS        := net.core net.dns net.sockets power vfs_pool
CAPSULE_LABEL            := MediaTek Wi-Fi
CAPSULE_SUMMARY          := MediaTek MT7921 and MT7922 Wi-Fi cards.
CAPSULE_PROVIDES         := nic wifi
include nonos-mk/capsule.mk
