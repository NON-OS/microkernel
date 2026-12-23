# ufs: UFS host controllers (UFSHCI 2.0 and later, and 1.x) on the listed
# ids, the ufs device of QEMU among them. PCI MMIO + DMA,
# polled: four DMA grants (transfer list, task list, command descriptor,
# 64 KiB data). Each UFS logical unit is a unit on the block wire.
# Raw sectors only; who may reach them is the medium rule the kernel checks
# (StoreWrite). No Crypto, no Network.

CAPSULE_SLUG             := driver-ufs
CAPSULE_HANDLE           := driver.ufs0
CAPSULE_DOMAIN           := systems.nonos
CAPSULE_DIR              := userland/capsule_driver_ufs
CAPSULE_BIN_NAME         := driver_ufs
CAPSULE_FEATURE          := nonos-capsule-driver-ufs
CAPSULE_NAMESPACE        := systems.nonos.driver.ufs0
CAPSULE_SERVICE_ENDPOINT := service:4238:driver.ufs0
CAPSULE_REPLY_ENDPOINT   := reply:4239:endpoint.4294967325
# IPC|Memory|Driver|DeviceEnum|Mmio|Dma = 0xB8018, the set driver.sdhci0
# holds. Driver covers MkPciConfigWrite. No Irq: completions are polled.
CAPSULE_REQUIRED_CAPS    := 0xB8018
# Debug, granted only by a build that compiles `capsule-serial-debug` (the
# development images): the kernel mirror folds it in through
# serial_debug_cap(), so the lines of the driver, its bring-up failure
# among them, reach the console there and nowhere else.
CAPSULE_OPTIONAL_CAPS    := 0x100
CAPSULE_KERNEL_MIRROR    := src/hardware/ufs_capsule

CAPSULE_IPC_PEERS        := net.dns net.sockets power vfs_pool
CAPSULE_LABEL            := UFS storage
CAPSULE_SUMMARY          := UFS storage, as in phones and some tablets.
CAPSULE_PROVIDES         := disk
include nonos-mk/capsule.mk
