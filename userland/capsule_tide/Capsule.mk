CAPSULE_SLUG             := tide
CAPSULE_HANDLE           := tide
CAPSULE_DOMAIN           := systems.nonos
CAPSULE_DIR              := userland/capsule_tide
CAPSULE_BIN_NAME         := tide
CAPSULE_FEATURE          := nonos-capsule-tide
CAPSULE_NAMESPACE        := systems.nonos.tide
CAPSULE_SERVICE_ENDPOINT := service:4620:engine.tide
CAPSULE_REPLY_ENDPOINT   := reply:4621:endpoint.tide.reply
# IPC | Memory | FileSystem | Debug | StreamImport
# = 0x08 | 0x10 | 0x40 | 0x100 | 0x4_0000_0000 = 0x4_0000_0158.
# FileSystem reads models off the data volume; StreamImport writes and
# removes sleeping sessions' caches there; Debug carries the stats line the
# event log reads.
CAPSULE_REQUIRED_CAPS    := 0x400000158
CAPSULE_KERNEL_MIRROR    := src/userspace/capsule_tide

include nonos-mk/capsule.mk
