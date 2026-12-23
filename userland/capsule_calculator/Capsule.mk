CAPSULE_SLUG             := calculator
CAPSULE_HANDLE           := app.calculator
CAPSULE_DOMAIN           := systems.nonos
CAPSULE_DIR              := userland/capsule_calculator
CAPSULE_BIN_NAME         := calculator
CAPSULE_FEATURE          := nonos-capsule-calculator
CAPSULE_NAMESPACE        := systems.nonos.app.calculator
CAPSULE_SERVICE_ENDPOINT := service:4720:app.calculator
CAPSULE_REPLY_ENDPOINT   := reply:4721:endpoint.app.calculator.reply
CAPSULE_INSTANCE_ENDPOINTS := service:4838:app.calculator.1 reply:4839:endpoint.app.calculator.1.reply service:4840:app.calculator.2 reply:4841:endpoint.app.calculator.2.reply
# CoreExec|IPC|Memory|GraphicsDisplayQuery|GraphicsSurfaceCreate
CAPSULE_REQUIRED_CAPS    := 0x1819
# Debug, granted only by a build that compiles `capsule-serial-debug`: the
# kernel mirror folds it in through serial_debug_cap(), for its [APP] log lines.
CAPSULE_OPTIONAL_CAPS    := 0x100
CAPSULE_KERNEL_MIRROR    := src/userspace/capsule_calculator

CAPSULE_IPC_PEERS        := app.* clipboard compositor desktop_shell input_router net.dns net.sockets policy power vfs_pool wm
CAPSULE_LABEL            := Calculator
CAPSULE_SUMMARY          := A calculator.
CAPSULE_NEEDS            := compositor wm input_router
include nonos-mk/capsule.mk
