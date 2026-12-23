# RTL8169: Realtek 8168/8169 gigabit NIC. PCI MMIO + DMA, polled.
# Raw Ethernet frames only; network policy belongs to the net-stack
# capsule. Signing, certificate, and manifest rules come from the
# shared hybrid-signature capsule macro.

CAPSULE_SLUG             := driver-rtl8169
CAPSULE_HANDLE           := driver.rtl8169_0
CAPSULE_DOMAIN           := systems.nonos
CAPSULE_DIR              := userland/capsule_driver_rtl8169
CAPSULE_BIN_NAME         := driver_rtl8169
CAPSULE_FEATURE          := nonos-capsule-driver-rtl8169
CAPSULE_NAMESPACE        := systems.nonos.driver.rtl8169_0
CAPSULE_SERVICE_ENDPOINT := service:4214:driver.rtl8169_0
CAPSULE_REPLY_ENDPOINT   := reply:4215:endpoint.4294967310
# IPC|Memory|Driver|DeviceEnum|Mmio|Dma = 0xB8018
# No Crypto: the station address is drawn with CryptoRandom, which every
# capsule may call, rather than read out of the IDR, and that draw fails
# closed, so without entropy the card never comes up. No Irq: the driver polls.
CAPSULE_REQUIRED_CAPS    := 0xB8018
# Debug, granted only by a build that compiles `capsule-serial-debug`: the
# kernel mirror folds it in through serial_debug_cap(). Every rtl8169: line
# goes out through mk_debug, which is gated on it, so without this bound the
# owner `log rtl8169` would show nothing of where a bring-up stopped.
CAPSULE_OPTIONAL_CAPS    := 0x100

CAPSULE_IPC_PEERS        := net.dns net.sockets power vfs_pool
CAPSULE_LABEL            := Realtek gigabit
CAPSULE_SUMMARY          := Realtek gigabit network ports of many PCs.
CAPSULE_PROVIDES         := nic
include nonos-mk/capsule.mk
