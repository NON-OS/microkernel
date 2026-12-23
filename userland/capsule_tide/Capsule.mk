CAPSULE_SLUG             := tide
CAPSULE_HANDLE           := tide
CAPSULE_DOMAIN           := systems.nonos
CAPSULE_DIR              := userland/capsule_tide
CAPSULE_BIN_NAME         := tide
CAPSULE_FEATURE          := nonos-capsule-tide
CAPSULE_NAMESPACE        := systems.nonos.tide
CAPSULE_SERVICE_ENDPOINT := service:4620:engine.tide
CAPSULE_REPLY_ENDPOINT   := reply:4621:endpoint.tide.reply
# IPC | Memory | FileSystem | GraphicsSurfaceCreate | StoreWrite | StreamImport
# = 0x08 | 0x10 | 0x40 | 0x1000 | 0x400_0000 | 0x4_0000_0000 = 0x4_0400_1058.
# FileSystem reads models off the data volume; StoreWrite with it imports
# a model the disk plan carries, held by the kernel to its signed digest;
# StreamImport writes and removes sleeping sessions' caches there.
# GraphicsSurfaceCreate registers the read surface the kernel lends the
# drive for a direct read (docs/kernel/tide-direct-read.md); it is never
# shared or shown.
CAPSULE_REQUIRED_CAPS    := 0x404001058
# Debug, granted only by a build that compiles `capsule-serial-debug`: the
# kernel mirror folds it in through serial_debug_cap(), for the [TIDE] lines
# (the stats records the event log reads, the workers, a failed wave).
CAPSULE_OPTIONAL_CAPS    := 0x100
CAPSULE_KERNEL_MIRROR    := src/userspace/capsule_tide
# A development capsule until the ceremony of the release signer signs its
# release artifacts: no make lane signs or enrolls it, and the flake seal
# enrolls it only in a development image, where the gates of the engine are
# measured.
CAPSULE_DEV_ONLY         := 1
# The development set builds it with the Tide gate (src/gate.rs).
CAPSULE_DEV_CARGO_FEATURES := gate
# DriveModels (1 << 49), the right to read the models drive (MkDriveRead,
# role 2), for a development image alone until the release trust set is
# sealed again with it (docs/release/0.9.4-gates.md). Only a development
# seal adds it to the manifest optional caps and the ceiling, and only a
# development kernel (nonos-dev-attest) asks for it when it spawns Tide.
CAPSULE_DEV_OPTIONAL_CAPS := 0x2000000000000

CAPSULE_IPC_PEERS        := power
CAPSULE_LABEL            := Tide
CAPSULE_SUMMARY          := Runs AI models on this machine, with no server.
CAPSULE_KIND             := ai
include nonos-mk/capsule.mk
