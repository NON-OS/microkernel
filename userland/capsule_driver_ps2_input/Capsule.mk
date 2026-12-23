# ps2_input: i8042 PS/2 keyboard and AUX mouse. Pure PIO + IRQ
# (IRQ1, IRQ12); no MMIO, no DMA. Posts decoded events to the kernel
# input ring, which InputSource allows. Reply
# inbox label mirrors the kernel-side transport in
# `src/hardware/ps2_kbd_capsule/client/transport.rs`.

CAPSULE_SLUG             := driver-ps2-input
CAPSULE_HANDLE           := driver.ps2_kbd0
CAPSULE_DOMAIN           := systems.nonos
CAPSULE_DIR              := userland/capsule_driver_ps2_input
CAPSULE_BIN_NAME         := driver_ps2_input
CAPSULE_FEATURE          := nonos-capsule-driver-ps2-input
CAPSULE_NAMESPACE        := systems.nonos.driver.ps2_kbd0
CAPSULE_SERVICE_ENDPOINT := service:4208:driver.ps2_kbd0
CAPSULE_REPLY_ENDPOINT   := reply:4209:endpoint.4294967306
# IPC|Memory|DeviceEnum|Driver|Irq|Pio|InputSource
# = 0x08|0x10|0x8000|0x10000|0x40000|0x100000|0x200000 = 0x358018
CAPSULE_REQUIRED_CAPS    := 0x358018
# Debug, granted only by a build that compiles `capsule-serial-debug` (the
# development images): the kernel mirror folds it in through
# serial_debug_cap(), so the lines of the driver reach the console there
# and nowhere else.
CAPSULE_OPTIONAL_CAPS    := 0x100
CAPSULE_KERNEL_MIRROR    := src/hardware/ps2_kbd_capsule

CAPSULE_IPC_PEERS        := app.* net.dns net.sockets policy power vfs_pool
CAPSULE_LABEL            := Built-in keyboard
CAPSULE_SUMMARY          := The keyboard and touchpad built into most laptops.
CAPSULE_PROVIDES         := keyboard pointer
include nonos-mk/capsule.mk
