# app_store: the marketplace window.
#
# A GUI capsule that talks to one service. IPC reaches market.index,
# Memory backs the heap, and the two graphics capabilities register and
# present its surface. It asks for nothing else: it installs nothing
# itself, so it needs neither ForeignExec nor any store authority, and a
# window that can only read the catalogue cannot be turned into one that
# rewrites it.
#
# It may also ask for an install, which is not the right to perform
# one: AppInstall names a package and the personality does the work
# under its own manifest. The window never gains ForeignExec.
# CoreExec|IPC|Memory|GraphicsDisplayQuery|GraphicsSurfaceCreate|AppInstall
CAPSULE_SLUG             := app_store
CAPSULE_HANDLE           := app.store
CAPSULE_DOMAIN           := systems.nonos
CAPSULE_DIR              := userland/capsule_app_store
CAPSULE_BIN_NAME         := app_store
CAPSULE_FEATURE          := nonos-capsule-app-store
CAPSULE_NAMESPACE        := systems.nonos.app.store
CAPSULE_SERVICE_ENDPOINT := service:4940:app.store
CAPSULE_REPLY_ENDPOINT   := reply:4941:endpoint.app.store.reply
CAPSULE_REQUIRED_CAPS    := 0x40001819
# Debug, granted only by a build that compiles `capsule-serial-debug`: the
# kernel mirror folds it in through serial_debug_cap(), for its [APP] log lines.
CAPSULE_OPTIONAL_CAPS    := 0x100
CAPSULE_KERNEL_MIRROR    := src/userspace/capsule_app_store

CAPSULE_IPC_PEERS        := app.* clipboard compositor desktop_shell input_router market.index net.anon net.dns net.sockets net.socks5 payment policy power tool.model-fetch vfs_pool wm
# Direct, the route that leaves in the clear: the development set alone.
CAPSULE_DEV_CARGO_FEATURES := direct-route

CAPSULE_LABEL            := Store
CAPSULE_SUMMARY          := The Store: finds, checks and installs programs.
CAPSULE_NEEDS            := compositor wm input_router market.index net.sockets
include nonos-mk/capsule.mk
