CAPSULE_SLUG             := power
CAPSULE_HANDLE           := power
CAPSULE_DOMAIN           := systems.nonos
CAPSULE_DIR              := userland/capsule_power
CAPSULE_BIN_NAME         := power
CAPSULE_FEATURE          := nonos-capsule-power
CAPSULE_NAMESPACE        := systems.nonos.power
CAPSULE_SERVICE_ENDPOINT := service:4448:power
CAPSULE_REPLY_ENDPOINT   := reply:4449:endpoint.power.reply
# The wiped power-off, held to the desktop shell (HELD) and served on the
# same inbox as power: the kernel registers it beside it at spawn
# (src/userspace/capsule_power/power_off.rs). The one owner of the name.
CAPSULE_INSTANCE_ENDPOINTS := service:4446:power.off
# IPC | Memory | PowerControl = 0x08 | 0x10 | 0x80000000000 = 0x80000000018
# PowerControl gates AdminReboot + AdminShutdown. No Admin.
# Debug deliberately absent: power_off must never leak to serial.
CAPSULE_REQUIRED_CAPS    := 0x80000000018
CAPSULE_KERNEL_MIRROR    := src/userspace/capsule_power

CAPSULE_IPC_PEERS        := acpi app.* desktop_shell net.dns net.sockets tool.install vfs_pool
CAPSULE_LABEL            := Power
CAPSULE_SUMMARY          := Turns the machine off and restarts it.
CAPSULE_WITHOUT          := Power Off would do nothing
CAPSULE_WANTS            := acpi
include nonos-mk/capsule.mk
