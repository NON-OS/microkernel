# xhci: USB 3 host controller. PCI MMIO + DMA, with one MSI-X or MSI vector
# when the bind succeeds and polling otherwise. xHCI is MMIO-only (no
# PIO). The capsule owns DCBAA, scratchpad, command ring, event ring +
# ERST; every completion is decided from the event ring, and the
# interrupt only parks the driver between polls.

CAPSULE_SLUG             := driver-xhci
CAPSULE_HANDLE           := driver.xhci0
CAPSULE_DOMAIN           := systems.nonos
CAPSULE_DIR              := userland/capsule_driver_xhci
CAPSULE_BIN_NAME         := driver_xhci
CAPSULE_FEATURE          := nonos-capsule-driver-xhci
CAPSULE_NAMESPACE        := systems.nonos.driver.xhci0
CAPSULE_SERVICE_ENDPOINT := service:4206:driver.xhci0
CAPSULE_REPLY_ENDPOINT   := reply:4207:endpoint.4294967307
# IPC|Memory|Driver|DeviceEnum|Mmio|Irq|Dma = 0xF8018
CAPSULE_REQUIRED_CAPS    := 0xF8018
# Debug, granted only by a build that compiles `capsule-serial-debug` (the
# development images): the kernel mirror folds it in through
# serial_debug_cap(), so the lines of the driver reach the console there and
# nowhere else.
CAPSULE_OPTIONAL_CAPS    := 0x100
CAPSULE_KERNEL_MIRROR    := src/hardware/xhci_capsule

CAPSULE_IPC_PEERS        := net.dns net.sockets power vfs_pool
CAPSULE_LABEL            := USB 3
CAPSULE_SUMMARY          := USB 3 ports, and every USB port of a newer machine.
CAPSULE_PROVIDES         := usb-host
include nonos-mk/capsule.mk
