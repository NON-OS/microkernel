CAPSULE_SLUG             := file-manager
CAPSULE_HANDLE           := app.file_manager
CAPSULE_DOMAIN           := systems.nonos
CAPSULE_DIR              := userland/capsule_file_manager
CAPSULE_BIN_NAME         := file_manager
CAPSULE_FEATURE          := nonos-capsule-file-manager
CAPSULE_NAMESPACE        := systems.nonos.app.file_manager
CAPSULE_SERVICE_ENDPOINT := service:4724:app.file_manager
CAPSULE_REPLY_ENDPOINT   := reply:4725:endpoint.app.file_manager.reply
CAPSULE_INSTANCE_ENDPOINTS := service:4858:app.file_manager.1 reply:4859:endpoint.app.file_manager.1.reply service:4860:app.file_manager.2 reply:4861:endpoint.app.file_manager.2.reply
# CoreExec|IPC|Memory|FileSystem|GraphicsDisplayQuery|GraphicsSurfaceCreate
CAPSULE_REQUIRED_CAPS    := 0x1859
# Debug, granted only by a build that compiles `capsule-serial-debug`: the
# kernel mirror folds it in through serial_debug_cap(), for its [APP] log lines.
CAPSULE_OPTIONAL_CAPS    := 0x100
CAPSULE_KERNEL_MIRROR    := src/userspace/capsule_file_manager

CAPSULE_IPC_PEERS        := app.* clipboard compositor desktop_shell drives input_router net.dns net.sockets policy power vfs_pool wm
CAPSULE_LABEL            := Files
CAPSULE_SUMMARY          := Files: opens, copies, moves and deletes your files.
CAPSULE_NEEDS            := compositor wm input_router
include nonos-mk/capsule.mk
