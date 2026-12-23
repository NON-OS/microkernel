# wm capsule. Owns window state (geometry, kind, visibility),
# z-order, focus, and lifecycle subscriptions. The app owns its
# surface and shares it directly with the compositor; the wm only
# carries metadata and pushes FOCUS_SET to the compositor when
# focus changes.

CAPSULE_SLUG             := wm
CAPSULE_HANDLE           := wm
CAPSULE_DOMAIN           := systems.nonos
CAPSULE_DIR              := userland/capsule_wm
CAPSULE_BIN_NAME         := wm
CAPSULE_FEATURE          := nonos-capsule-wm
CAPSULE_NAMESPACE        := systems.nonos.wm
CAPSULE_SERVICE_ENDPOINT := service:4330:wm
CAPSULE_REPLY_ENDPOINT   := reply:4331:endpoint.wm.reply
# IPC | Memory = 0x08 | 0x10 = 0x18
# Debug deliberately absent: wm emits no MkDebug markers in steady state.
# The NO LOGS / NO TRACES posture refuses any serial surface.
CAPSULE_REQUIRED_CAPS    := 0x18
CAPSULE_KERNEL_MIRROR    := src/userspace/capsule_wm

CAPSULE_IPC_PEERS        := app.* compositor desktop_shell input_router net.dns net.sockets power vfs_pool
CAPSULE_LABEL            := Window moves and sizes
CAPSULE_SUMMARY          := Moves, sizes and stacks windows.
CAPSULE_WITHOUT          := no app window would open
CAPSULE_NEEDS            := compositor input_router
include nonos-mk/capsule.mk
