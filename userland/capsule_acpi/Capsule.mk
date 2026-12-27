# acpi: the AML of the platform, run in a capsule. Reaches firmware registers
# only through the ACPI of the kernel grant rule (MkAcpiTable, MkAcpiRegion,
# MkAcpiPort, MkAcpiPci); claims the SCI record and nothing else; no DMA.
# IPC|Memory|DeviceEnum|Driver|Irq|AcpiOwner|PowerControl
# = 0x08|0x10|0x8000|0x10000|0x40000|0x20000000000|0x80000000000 = 0xA0000058018
# AcpiOwner gates the calls of the ACPI owner; PowerControl gates AdminShutdown,
# which the path of the power button makes. No Admin.

CAPSULE_SLUG             := acpi
CAPSULE_HANDLE           := acpi
CAPSULE_DOMAIN           := systems.nonos
CAPSULE_DIR              := userland/capsule_acpi
CAPSULE_BIN_NAME         := acpi
CAPSULE_FEATURE          := nonos-capsule-acpi
CAPSULE_NAMESPACE        := systems.nonos.acpi
CAPSULE_SERVICE_ENDPOINT := service:4530:acpi
CAPSULE_REPLY_ENDPOINT   := reply:4531:endpoint.acpi.reply
CAPSULE_REQUIRED_CAPS    := 0xA0000058018
# Debug (0x100), for its serial lines in a build with capsule serial debug.
CAPSULE_OPTIONAL_CAPS    := 0x100
CAPSULE_KERNEL_MIRROR    := src/userspace/capsule_acpi
# Every image runs the power-only build: batteries, AC, lids, buttons and
# the EC, and nothing that acts beyond them (src/release/rule.rs).
CAPSULE_CARGO_FEATURES   := release-power-only

CAPSULE_IPC_PEERS        := app.settings app.settings.1 app.settings.2 desktop_shell driver.gpio0 driver.i2c_hid0 driver.i2c_hid1 driver.i2c_pci0 driver.ps2_kbd0 driver.spi_hid0 net.dns net.sockets power vfs_pool
CAPSULE_LABEL            := Firmware events
CAPSULE_SUMMARY          := Battery, buttons, lid and other firmware events.
include nonos-mk/capsule.mk
