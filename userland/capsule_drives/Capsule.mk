CAPSULE_SLUG             := drives
CAPSULE_HANDLE           := drives
CAPSULE_DOMAIN           := systems.nonos
CAPSULE_DIR              := userland/capsule_drives
CAPSULE_BIN_NAME         := drives
CAPSULE_FEATURE          := nonos-capsule-drives
CAPSULE_NAMESPACE        := systems.nonos.drives
CAPSULE_SERVICE_ENDPOINT := service:4456:drives
CAPSULE_REPLY_ENDPOINT   := reply:4457:endpoint.drives.reply
# IPC | Memory = 0x08 | 0x10
# No right to a stick: the kernel grants none yet, so the service makes no
# stick call and says USB drives cannot be opened.
# No Debug: the service logs nothing of what a stick holds.
CAPSULE_REQUIRED_CAPS    := 0x18
CAPSULE_KERNEL_MIRROR    := src/userspace/capsule_drives
# A development capsule: no make lane signs it; the seal enrols it only for
# a development image that names nonos-capsule-drives.
CAPSULE_DEV_ONLY         := 1

CAPSULE_IPC_PEERS        := app.file_manager
CAPSULE_LABEL            := USB drives
CAPSULE_SUMMARY          := Shows a USB stick in Files and ejects it safely.
include nonos-mk/capsule.mk
