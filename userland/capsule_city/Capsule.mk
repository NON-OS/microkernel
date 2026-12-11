CAPSULE_SLUG             := city
CAPSULE_HANDLE           := app.city
CAPSULE_DOMAIN           := systems.nonos
CAPSULE_DIR              := userland/capsule_city
CAPSULE_BIN_NAME         := city
CAPSULE_NAMESPACE        := systems.nonos.app.city
CAPSULE_SERVICE_ENDPOINT := service:5230:app.city
CAPSULE_REPLY_ENDPOINT   := reply:5231:endpoint.app.city.reply
# CoreExec|IPC|Memory|FileSystem|GraphicsDisplayQuery|GraphicsSurfaceCreate|
# AttestRead: FileSystem for the flight recorder logs under /home/.city;
# AttestRead for the process table unredacted, the attestation registry
# and the kernel log tail the refusals of the city are read from.
CAPSULE_REQUIRED_CAPS    := 0x80001859

CAPSULE_IPC_PEERS        := app.* clipboard compositor desktop_shell input_router net.dns net.nym net.sockets policy power tool.tokei vfs_pool wm
include nonos-mk/capsule.mk
