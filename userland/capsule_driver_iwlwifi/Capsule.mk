# iwlwifi: Intel Wi-Fi PCIe capsule. Hardware authority is brokered
# DeviceClaim/MMIO/IRQ/DMA only; the station address and the join
# secrets are drawn with CryptoRandom, which every capsule may call, so no
# Crypto. The WPA2/WPA3 join runs here through the linked
# nonos_wifi_core; DHCP, IP, and sockets stay in upper network capsules.

CAPSULE_SLUG             := driver-iwlwifi
CAPSULE_HANDLE           := driver.iwlwifi0
CAPSULE_DOMAIN           := systems.nonos
CAPSULE_DIR              := userland/capsule_driver_iwlwifi
CAPSULE_BIN_NAME         := driver_iwlwifi
CAPSULE_FEATURE          := nonos-capsule-driver-iwlwifi
CAPSULE_NAMESPACE        := systems.nonos.driver.iwlwifi0
CAPSULE_SERVICE_ENDPOINT := service:4228:driver.iwlwifi0
CAPSULE_REPLY_ENDPOINT   := reply:4229:endpoint.4294967317
# IPC|Memory|Driver|DeviceEnum|Mmio|Irq|Dma = 0xF8018
# No Crypto: CryptoRandom, which every capsule may call, draws the per-boot station address and each join nonces and SAE secrets.
CAPSULE_REQUIRED_CAPS    := 0xF8018
# Debug, granted only by a build that compiles `capsule-serial-debug` (the
# development images): the kernel mirror folds it in through
# serial_debug_cap(), so the lines of the driver reach the console there and
# nowhere else.
CAPSULE_OPTIONAL_CAPS    := 0x100
CAPSULE_KERNEL_MIRROR    := src/hardware/iwlwifi_capsule

CAPSULE_IPC_PEERS        := net.core net.dns net.sockets power vfs_pool
CAPSULE_LABEL            := Intel Wi-Fi
CAPSULE_SUMMARY          := Intel Wi-Fi cards.
CAPSULE_PROVIDES         := nic wifi
include nonos-mk/capsule.mk
