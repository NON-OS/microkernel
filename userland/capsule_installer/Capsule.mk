# installer: userland install authority. Receives a verified
# install request from the trusted market driver and, for paid
# listings, gates the install on a settled NOX receipt produced by
# capsule_payment. Holds no key material. Needs IPC for mk_ipc_* and
# Memory for the heap.

CAPSULE_SLUG             := installer
CAPSULE_HANDLE           := installer
CAPSULE_DOMAIN           := systems.nonos
CAPSULE_DIR              := userland/capsule_installer
CAPSULE_BIN_NAME         := installer
CAPSULE_FEATURE          := nonos-capsule-installer
CAPSULE_NAMESPACE        := systems.nonos.installer
CAPSULE_SERVICE_ENDPOINT := service:4112:installer
CAPSULE_REPLY_ENDPOINT   := reply:4113:endpoint.4294967322
# CoreExec | IPC | Memory | FileSystem | SpawnBroker = 0x01 | 0x08 | 0x10 | 0x40 | 0x800000 = 0x800059
# SpawnBroker lets this installer attribute a capsule it loads on a
# requester behalf to that requester pid instead of its own, so the
# requester can mk_wait/mk_kill/mk_proc_input/mk_proc_output the child.
CAPSULE_REQUIRED_CAPS    := 0x800059
CAPSULE_KERNEL_MIRROR    := src/userspace/capsule_installer

CAPSULE_IPC_PEERS        := app.* clipboard compositor desktop_shell input_router market.index net.dns net.sockets nox_probe nox_settle payment policy power vfs_pool wm
CAPSULE_LABEL            := Store installer
CAPSULE_SUMMARY          := Checks a program and installs it for the Store.
include nonos-mk/capsule.mk
