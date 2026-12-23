# ax88179: ASIX AX88179 and AX88178A USB 3.0 gigabit Ethernet driver, and
# the adapters sold under other names around them. It finds its device
# through the USB hosts, brings the chip up through its vendor register
# access, and serves Ethernet frames to net.core over NNET.

CAPSULE_SLUG             := driver-ax88179
CAPSULE_HANDLE           := driver.ax88179_0
CAPSULE_DOMAIN           := systems.nonos
CAPSULE_DIR              := userland/capsule_driver_ax88179
CAPSULE_BIN_NAME         := driver_ax88179
CAPSULE_FEATURE          := nonos-capsule-driver-ax88179
CAPSULE_NAMESPACE        := systems.nonos.driver.ax88179_0
CAPSULE_SERVICE_ENDPOINT := service:4256:driver.ax88179_0
CAPSULE_REPLY_ENDPOINT   := reply:4257:endpoint.4294967363
# IPC | Memory = 0x08 | 0x10 = 0x18. The loop drops what it sent itself
# by its own pid, read back through MkServiceLookup (IPC) rather than
# MkGetPid, so no CoreExec.
# No Driver/DeviceEnum/Mmio/Irq/Dma/Pio: the chip is reached only through
# the USB host control and bulk transfers. No InputSource (0x200000, bit
# 21), which posts to and drains the keystroke ring: a NIC has no use for
# it. No Crypto: the station address is drawn with CryptoRandom, which
# every capsule may call, once a run, before the first bind, written into
# the station register of the chip, never the chip; without entropy no
# device is bound.
CAPSULE_REQUIRED_CAPS    := 0x18
# Debug (0x100, bit 8), granted only by a build that compiles
# `capsule-serial-debug`: it carries the [usbnet ax88179] lines, which no
# frame and no station address reaches.
CAPSULE_OPTIONAL_CAPS    := 0x100
CAPSULE_KERNEL_MIRROR    := src/hardware/ax88179_capsule

CAPSULE_IPC_PEERS        := driver.ehci0 driver.ohci0 driver.uhci0 driver.xhci0 net.dns net.sockets power vfs_pool
CAPSULE_LABEL            := ASIX USB Ethernet
CAPSULE_SUMMARY          := USB to Ethernet adapters with an ASIX AX88179 chip.
CAPSULE_NEEDS            := usb-host
CAPSULE_PROVIDES         := nic
include nonos-mk/capsule.mk
