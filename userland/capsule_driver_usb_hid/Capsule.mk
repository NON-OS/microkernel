# usb_hid: USB HID class driver. Consumes descriptor bytes and
# HID boot reports supplied by the USB host-controller service.
# It owns class parsing and event normalization only; xHCI owns
# hardware transfer mechanics.

CAPSULE_SLUG             := driver-usb-hid
CAPSULE_HANDLE           := driver.usb_hid0
CAPSULE_DOMAIN           := systems.nonos
CAPSULE_DIR              := userland/capsule_driver_usb_hid
CAPSULE_BIN_NAME         := driver_usb_hid
CAPSULE_FEATURE          := nonos-capsule-driver-usb-hid
CAPSULE_NAMESPACE        := systems.nonos.driver.usb_hid0
CAPSULE_SERVICE_ENDPOINT := service:4222:driver.usb_hid0
CAPSULE_REPLY_ENDPOINT   := reply:4223:endpoint.4294967314
CAPSULE_REQUIRED_CAPS    := 0x200018
# Debug, granted only by a build that compiles `capsule-serial-debug` (the
# development images): the kernel mirror folds it in through
# serial_debug_cap(), so the lines of the driver reach the console there and
# nowhere else.
CAPSULE_OPTIONAL_CAPS    := 0x100

CAPSULE_IPC_PEERS        := app.* driver.ehci0 driver.ohci0 driver.uhci0 driver.xhci0 net.dns net.sockets policy power vfs_pool
CAPSULE_LABEL            := USB keyboard and mouse
CAPSULE_SUMMARY          := USB keyboards and mice.
CAPSULE_NEEDS            := usb-host
CAPSULE_PROVIDES         := keyboard pointer
include nonos-mk/capsule.mk
