# x86 GPIO controller capsule. Hardware-facing only: claims the GPIO
# controllers the kernel published from ACPI, maps their windows, arms the
# _AEI pins and the serial-bus devices' GpioInt pins, and hands each
# pending pin to capsule_acpi or to its device's holder.

CAPSULE_SLUG             := driver-gpio
CAPSULE_HANDLE           := driver.gpio0
CAPSULE_DOMAIN           := systems.nonos
CAPSULE_DIR              := userland/capsule_driver_gpio
CAPSULE_BIN_NAME         := driver_gpio
CAPSULE_FEATURE          := nonos-capsule-driver-gpio
CAPSULE_NAMESPACE        := systems.nonos.driver.gpio0
CAPSULE_SERVICE_ENDPOINT := service:4236:driver.gpio0
CAPSULE_REPLY_ENDPOINT   := reply:4237:endpoint.4294967392
# IPC|Memory|DeviceEnum|Driver|Mmio|Irq = 0x78018
CAPSULE_REQUIRED_CAPS    := 0x78018
# Debug, granted only by a build that compiles `capsule-serial-debug` (the
# development images): the kernel mirror folds it in through
# serial_debug_cap(), so the driver's own lines reach the console there
# and nowhere else.
CAPSULE_OPTIONAL_CAPS    := 0x100
CAPSULE_KERNEL_MIRROR    := src/hardware/gpio_capsule

CAPSULE_LABEL            := Laptop signal lines
CAPSULE_SUMMARY          := Lines that laptop touchpads and lids report on.
include nonos-mk/capsule.mk
# Builds and is proven on the host. Its wire was never checked against the client, and it has no
# catalogue entry or seal yet, so no profile ships it. The kernel mirror above stays in the tree,
# built only under its feature; remove this marker when a profile carries the capsule.
CAPSULE_NOT_IN_IMAGE     := 1
