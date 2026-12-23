CAPSULE_SLUG             := browser
CAPSULE_HANDLE           := app.browser
CAPSULE_DOMAIN           := systems.nonos
CAPSULE_DIR              := userland/capsule_browser
CAPSULE_BIN_NAME         := browser
CAPSULE_FEATURE          := nonos-capsule-browser
CAPSULE_NAMESPACE        := systems.nonos.app.browser
CAPSULE_SERVICE_ENDPOINT := service:4760:app.browser
CAPSULE_REPLY_ENDPOINT   := reply:4761:endpoint.app.browser.reply
# Endpoints for up to three extra on-demand windows. Each pair is declared in
# the signed manifest so a runtime-spawned instance can register its own
# service and receive its own compositor window.
CAPSULE_INSTANCE_ENDPOINTS := \
	service:4762:app.browser.1 reply:4763:endpoint.app.browser.1.reply \
	service:4764:app.browser.2 reply:4765:endpoint.app.browser.2.reply \
	service:4766:app.browser.3 reply:4767:endpoint.app.browser.3.reply
# CoreExec|Network|IPC|Memory|Crypto|FileSystem|GraphicsDisplayQuery|GraphicsSurfaceCreate
CAPSULE_REQUIRED_CAPS    := 0x187d
# Debug, granted only by a build that compiles `capsule-serial-debug`: the
# kernel mirror folds it in through serial_debug_cap(), for the [BROWSER lines.
CAPSULE_OPTIONAL_CAPS    := 0x100
CAPSULE_KERNEL_MIRROR    := src/userspace/capsule_browser

CAPSULE_IPC_PEERS        := app.* clipboard compositor crypto_pool desktop_shell input_router net.anon net.dns net.sockets net.socks5 policy power vfs_pool wm
# Direct, the route that leaves in the clear: the development set alone.
CAPSULE_DEV_CARGO_FEATURES := direct-route

CAPSULE_LABEL            := Browser
CAPSULE_SUMMARY          := A web browser that can go through Tor or Nym.
CAPSULE_NEEDS            := compositor wm input_router net.sockets
include nonos-mk/capsule.mk
