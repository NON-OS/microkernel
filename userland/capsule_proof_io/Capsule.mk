# proof_io: first signed userland capsule on the verified spawn
# path. Tiny `_start` does MkDebug + MkExit so the boot serial
# proves SYSCALL/SYSRET round-trip end-to-end before any heavier
# capsule comes up. No drivers, no broker resources: IPC and Memory,
# and Debug for the line that is its whole output.

CAPSULE_SLUG               := proof-io
CAPSULE_HANDLE             := proof_io
CAPSULE_DOMAIN             := systems.nonos
CAPSULE_DIR                := userland/capsule_proof_io
CAPSULE_BIN_NAME           := proof_io
CAPSULE_FEATURE            := nonos-capsule-proof-io
CAPSULE_NAMESPACE          := systems.nonos.proof_io
CAPSULE_SERVICE_ENDPOINT   := service:4500:proof_io
CAPSULE_REPLY_ENDPOINT     := reply:4501:endpoint.proof_io.reply
# IPC | Memory = 0x08 | 0x10 = 0x18, Debug optional.
CAPSULE_REQUIRED_CAPS      := 0x18
# Debug, granted only by a build that compiles `capsule-serial-debug`: the
# kernel mirror folds it in through serial_debug_cap(). A kernel without it
# runs the proof silent, and its third step is then refused for the bit.
CAPSULE_OPTIONAL_CAPS      := 0x100
CAPSULE_KERNEL_MIRROR      := src/userspace/capsule_proof_io
# Built with alloc, the default: on aarch64 its Tide class check
# (src/tide_class.rs) runs the engine kernels over heap batches.

CAPSULE_IPC_PEERS        := net.dns net.sockets power vfs_pool
CAPSULE_KIND             := test
CAPSULE_LABEL            := First program
CAPSULE_SUMMARY          := The first program started: shows programs run.
include nonos-mk/capsule.mk
