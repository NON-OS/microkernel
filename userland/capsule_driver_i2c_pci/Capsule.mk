# Intel LPSS I2C PCI controller capsule. Hardware-facing only:
# PCI discovery, MMIO register window, controller identity, and
# timing telemetry. HID-over-I2C/input policy stays above this
# driver. The engine polls, so no Irq: the kernel lets an Irq holder
# post input events, and this bus driver has none to post.

CAPSULE_SLUG             := driver-i2c-pci
CAPSULE_HANDLE           := driver.i2c_pci0
CAPSULE_DOMAIN           := systems.nonos
CAPSULE_DIR              := userland/capsule_driver_i2c_pci
CAPSULE_BIN_NAME         := driver_i2c_pci
CAPSULE_FEATURE          := nonos-capsule-driver-i2c-pci
CAPSULE_NAMESPACE        := systems.nonos.driver.i2c_pci0
CAPSULE_SERVICE_ENDPOINT := service:4230:driver.i2c_pci0
CAPSULE_REPLY_ENDPOINT   := reply:4231:endpoint.4294967318
# IPC|Memory|DeviceEnum|Driver|Mmio
# = 0x08|0x10|0x8000|0x10000|0x20000 = 0x38018
CAPSULE_REQUIRED_CAPS    := 0x38018
# Debug, granted only by a build that compiles `capsule-serial-debug` (the
# development images): the kernel mirror folds it in through
# serial_debug_cap(), so the lines of the driver reach the console there and
# nowhere else.
CAPSULE_OPTIONAL_CAPS    := 0x100
CAPSULE_KERNEL_MIRROR    := src/hardware/i2c_pci_capsule

# The HID drivers are named only to ask the registry which pid owns each
# (src/clients.rs); their endpoints are held to setup, so nothing is sent.
CAPSULE_IPC_PEERS        := driver.gpio0 driver.i2c_hid0 driver.i2c_hid1 net.dns net.sockets power vfs_pool
CAPSULE_LABEL            := Intel I2C bus
CAPSULE_SUMMARY          := The Intel laptop bus that touchpads sit on.
include nonos-mk/capsule.mk

