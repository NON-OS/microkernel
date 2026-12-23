CAPSULE_SLUG             := about
CAPSULE_HANDLE           := app.about
CAPSULE_DOMAIN           := systems.nonos
CAPSULE_DIR              := userland/capsule_about
CAPSULE_BIN_NAME         := about
CAPSULE_FEATURE          := nonos-capsule-about
CAPSULE_NAMESPACE        := systems.nonos.app.about
CAPSULE_SERVICE_ENDPOINT := service:4710:app.about
CAPSULE_REPLY_ENDPOINT   := reply:4711:endpoint.app.about.reply
CAPSULE_INSTANCE_ENDPOINTS := service:4846:app.about.1 reply:4847:endpoint.app.about.1.reply service:4848:app.about.2 reply:4849:endpoint.app.about.2.reply
# CoreExec|IPC|Memory|GraphicsDisplayQuery|GraphicsSurfaceCreate|AttestRead
CAPSULE_REQUIRED_CAPS    := 0x80001819
# Debug, granted only by a build that compiles `capsule-serial-debug`: the
# kernel mirror folds it in through serial_debug_cap(), for its [APP] log lines.
CAPSULE_OPTIONAL_CAPS    := 0x100
CAPSULE_KERNEL_MIRROR    := src/userspace/capsule_about

CAPSULE_IPC_PEERS        := app.* attest clipboard compositor desktop_shell driver.bga0 driver.bootfb0 driver.hv_synthvid0 driver.intel_display0 driver.virtio_gpu0 driver.vmware_svga0 input_router policy power vfs_pool wm
# Direct, the route that leaves in the clear: the development set alone.
CAPSULE_DEV_CARGO_FEATURES := direct-route

CAPSULE_LABEL            := About
CAPSULE_SUMMARY          := Shows version, hardware and proof of this start.
CAPSULE_NEEDS            := compositor wm input_router
include nonos-mk/capsule.mk
