# i2c_hid: HID-over-I2C class driver. Asks the policy store for the
# keyboard layout of a keyboard it drives. Consumes bounded I2C
# transfers from driver.i2c_pci0 and owns HID descriptor discovery
# only. The PCI controller capsule owns hardware access.

CAPSULE_SLUG             := driver-i2c-hid
CAPSULE_HANDLE           := driver.i2c_hid0
CAPSULE_DOMAIN           := systems.nonos
CAPSULE_DIR              := userland/capsule_driver_i2c_hid
CAPSULE_BIN_NAME         := driver_i2c_hid
CAPSULE_FEATURE          := nonos-capsule-driver-i2c-hid
CAPSULE_NAMESPACE        := systems.nonos.driver.i2c_hid0
CAPSULE_SERVICE_ENDPOINT := service:4232:driver.i2c_hid0
CAPSULE_REPLY_ENDPOINT   := reply:4233:endpoint.4294967319
# The same image a second time, for a second device on I2C: a keyboard beside
# the touchpad, each driven by a process that reaches its own device alone.
CAPSULE_INSTANCE_ENDPOINTS := service:4308:driver.i2c_hid1 reply:4309:endpoint.driver.i2c_hid1.reply
CAPSULE_REQUIRED_CAPS    := 0x200018
# Debug, granted only by a build that compiles `capsule-serial-debug`: the
# kernel mirror folds it in through serial_debug_cap().
CAPSULE_OPTIONAL_CAPS    := 0x100
CAPSULE_KERNEL_MIRROR    := src/userspace/capsule_driver_i2c_hid

CAPSULE_IPC_PEERS        := driver.i2c_pci0 net.dns net.sockets policy power vfs_pool
CAPSULE_LABEL            := Touchpads and keyboards on I2C
CAPSULE_SUMMARY          := Laptop touchpads, touchscreens and keyboards.
CAPSULE_NEEDS            := driver.i2c_pci0
CAPSULE_PROVIDES         := keyboard pointer
include nonos-mk/capsule.mk
