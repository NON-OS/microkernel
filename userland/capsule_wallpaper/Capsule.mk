CAPSULE_SLUG             := wallpaper
CAPSULE_HANDLE           := wallpaper
CAPSULE_DOMAIN           := systems.nonos
CAPSULE_DIR              := userland/capsule_wallpaper
CAPSULE_BIN_NAME         := wallpaper
CAPSULE_FEATURE          := nonos-capsule-wallpaper
CAPSULE_NAMESPACE        := systems.nonos.wallpaper
CAPSULE_SERVICE_ENDPOINT := service:4340:wallpaper
CAPSULE_REPLY_ENDPOINT   := reply:4341:endpoint.wallpaper.reply
# IPC | Memory | GraphicsDisplayQuery | GraphicsSurfaceCreate
# = 0x08 | 0x10 | 0x800 | 0x1000 = 0x1818
CAPSULE_REQUIRED_CAPS    := 0x1818
# Debug, granted only by a build that compiles `capsule-serial-debug` (the
# development images): the kernel mirror folds it in through
# serial_debug_cap(), so the lines of the wallpaper reach the console there
# and nowhere else.
CAPSULE_OPTIONAL_CAPS    := 0x100
CAPSULE_KERNEL_MIRROR    := src/userspace/capsule_wallpaper

CAPSULE_IPC_PEERS        := app.* compositor desktop_shell net.dns net.sockets policy power vfs_pool wallpaper_catalog
CAPSULE_LABEL            := Desktop background
CAPSULE_SUMMARY          := Paints the background of the desktop.
CAPSULE_NEEDS            := compositor
include nonos-mk/capsule.mk
