# input_probe capsule. Test-only input-echo surface for the
# input-stack end-to-end harness: renders to a compositor surface
# exactly like desktop_shell, subscribes to input deliveries and
# echoes them back on-screen. Mirrors desktop_shell leaf-renderer
# capset (no SurfaceMap/Present: those are compositor/driver caps).
# IPC | Memory | GraphicsSurfaceCreate = 0x1018.
# No GraphicsDisplayQuery: it learns the screen size from the compositor
# and makes neither call that bit admits.

CAPSULE_SLUG             := input-probe
CAPSULE_HANDLE           := app.input_probe
CAPSULE_DOMAIN           := systems.nonos
CAPSULE_DIR              := userland/capsule_input_probe
CAPSULE_BIN_NAME         := input_probe
CAPSULE_FEATURE          := nonos-capsule-input-probe
CAPSULE_NAMESPACE        := systems.nonos.app.input_probe
CAPSULE_SERVICE_ENDPOINT := service:4792:app.input_probe
CAPSULE_REPLY_ENDPOINT   := reply:4793:endpoint.app.input_probe.reply
CAPSULE_REQUIRED_CAPS    := 0x1018
CAPSULE_KERNEL_MIRROR    := src/userspace/capsule_input_probe

CAPSULE_IPC_PEERS        := app.* clipboard compositor desktop_shell input_router net.dns net.sockets policy power vfs_pool wm
CAPSULE_LABEL            := Key injection
CAPSULE_SUMMARY          := Injects key presses to test the input path.
CAPSULE_NEEDS            := compositor wm input_router
CAPSULE_KIND             := test
include nonos-mk/capsule.mk
