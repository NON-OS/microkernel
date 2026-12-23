CAPSULE_BUILD_STD        := std,panic_abort
CAPSULE_SLUG             := mdview
CAPSULE_HANDLE           := mdview
CAPSULE_DOMAIN           := com.example
CAPSULE_DIR              := userland/capsule_mdview
CAPSULE_BIN_NAME         := mdview
CAPSULE_NAMESPACE        := com.example.mdview
CAPSULE_SERVICE_ENDPOINT := service:4922:com.example.mdview
CAPSULE_REPLY_ENDPOINT   := reply:4923:endpoint.com.example.mdview.reply
# CoreExec|IPC|Memory|FileSystem|GraphicsDisplayQuery|GraphicsSurfaceCreate
CAPSULE_REQUIRED_CAPS    := 0x1859

CAPSULE_IPC_PEERS        := app.* clipboard compositor desktop_shell input_router net.dns net.sockets policy power vfs_pool wm
CAPSULE_SUMMARY          := Shows Markdown files.
CAPSULE_KIND             := tool
include nonos-mk/capsule.mk
