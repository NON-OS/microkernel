# install-cli: the installer from the terminal. Same crates, the same
# authority less the window display bits, and the same typed-word
# confirmation as the window; built on the std PAL so
# it reads its arguments and its confirmation like any command-line tool, and
# registered by hand in the tool registry of the kernel rather than through
# apps.list, because it is ours and not a crates.io crate.

CAPSULE_BUILD_STD          := std,panic_abort
CAPSULE_SLUG               := install-cli
CAPSULE_HANDLE             := tool.install
CAPSULE_DOMAIN             := systems.nonos
CAPSULE_DIR                := userland/tool_install
CAPSULE_BIN_NAME           := install-cli
CAPSULE_FEATURE            := nonos-capsule-install-cli
CAPSULE_NAMESPACE          := systems.nonos.tool.install
CAPSULE_SERVICE_ENDPOINT   := service:4934:tool.install
CAPSULE_REPLY_ENDPOINT     := reply:4935:endpoint.tool.install.reply
# CoreExec|IPC|Memory|FileSystem|DeviceEnum|StoreWrite, Debug
# optional; FileSystem because what it carries comes through vfs, as the
# window does (src/cli/carry.rs). No
# GraphicsDisplayQuery or GraphicsSurfaceCreate: it draws nothing, and the
# kernel grants it its own set (capsule_install::CLI_CAPS), not those of the window.
CAPSULE_REQUIRED_CAPS      := 0x04008059
# Debug, installed only when the spawn grant names it, which the kernel
# serial_debug_cap() does on a `capsule-serial-debug` build.
CAPSULE_OPTIONAL_CAPS      := 0x100
CAPSULE_IPC_PEERS        := app.* driver.ahci0 driver.buslogic0 driver.mpt0 driver.nvme0 driver.piix_ide0 driver.pvscsi0 driver.rtsx0 driver.sdhci0 driver.storvsc0 driver.ufs0 driver.virtio_blk0 driver.virtio_blk1 driver.virtio_blk2 driver.virtio_blk3 driver.virtio_scsi0 net.dns net.sockets policy power vfs_pool
CAPSULE_LABEL            := Install from Terminal
CAPSULE_SUMMARY          := Installs NONOS on a disk from the Terminal.
CAPSULE_NEEDS            := app.terminal disk
include nonos-mk/capsule.mk
