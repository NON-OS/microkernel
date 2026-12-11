CAPSULE_SLUG             := tide
CAPSULE_HANDLE           := tide
CAPSULE_DOMAIN           := systems.nonos
CAPSULE_DIR              := userland/capsule_tide
CAPSULE_BIN_NAME         := tide
CAPSULE_FEATURE          := nonos-capsule-tide
CAPSULE_NAMESPACE        := systems.nonos.tide
CAPSULE_SERVICE_ENDPOINT := service:4620:engine.tide
CAPSULE_REPLY_ENDPOINT   := reply:4621:endpoint.tide.reply
# IPC | Memory | FileSystem | StreamImport
# = 0x08 | 0x10 | 0x40 | 0x4_0000_0000 = 0x4_0000_0058.
# FileSystem reads models off the data volume; StreamImport writes and
# removes sleeping sessions' caches there.
CAPSULE_REQUIRED_CAPS    := 0x400000058
# Debug, granted only by a build that compiles `capsule-serial-debug`: the
# kernel mirror folds it in through serial_debug_cap(), for the [TIDE] lines
# (the stats records the event log reads, the workers, a failed wave).
CAPSULE_OPTIONAL_CAPS    := 0x100
CAPSULE_KERNEL_MIRROR    := src/userspace/capsule_tide

include nonos-mk/capsule.mk
