# apple_hid: the built-in keyboard and trackpad of an Apple silicon Mac. It
# takes raw HID records from the kernel, which runs the transport to the
# coprocessor in front of both, and posts keys and pointer events. It holds
# no hardware.

CAPSULE_SLUG             := driver-apple-hid
CAPSULE_HANDLE           := driver.apple_hid0
CAPSULE_DOMAIN           := systems.nonos
CAPSULE_DIR              := userland/capsule_driver_apple_hid
CAPSULE_BIN_NAME         := driver_apple_hid
CAPSULE_FEATURE          := nonos-capsule-driver-apple-hid
CAPSULE_NAMESPACE        := systems.nonos.driver.apple_hid0
CAPSULE_SERVICE_ENDPOINT := service:4556:driver.apple_hid0
CAPSULE_REPLY_ENDPOINT   := reply:4557:endpoint.4294967491
# IPC, Memory and InputSource: asks the policy store for the keyboard
# layout, takes the records of the keyboard and trackpad and posts events.
CAPSULE_REQUIRED_CAPS    := 0x200018
# Debug, granted only by a build that compiles `capsule-serial-debug`.
CAPSULE_OPTIONAL_CAPS    := 0x100
CAPSULE_KERNEL_MIRROR    := src/hardware/apple_hid_capsule
# Only an aarch64 kernel compiles with it (src/arch/apple_hid.rs), and every
# aarch64 image is a development image: no release signs it.
CAPSULE_ARCH             := aarch64
CAPSULE_DEV_ONLY         := 1

CAPSULE_IPC_PEERS        := policy
CAPSULE_LABEL            := Built-in Mac keyboard and trackpad
CAPSULE_SUMMARY          := The keyboard and trackpad of an Apple silicon Mac.
CAPSULE_PROVIDES         := keyboard pointer
include nonos-mk/capsule.mk
