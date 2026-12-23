# ramfs: RAM-resident filesystem capsule. Pure userland service
# capsule with no broker hardware authority; uses Crypto for each
# file random key and nonce and the ChaCha20-Poly1305 seal and open
# (CryptoRandom, CryptoEncrypt, CryptoDecrypt). The kernel-side mirror provides the
# in-init spawn entry (`spawn_ramfs_capsule`).

CAPSULE_SLUG             := ramfs
CAPSULE_HANDLE           := ramfs
CAPSULE_DOMAIN           := systems.nonos
CAPSULE_DIR              := userland/capsule_ramfs
CAPSULE_BIN_NAME         := ramfs
CAPSULE_FEATURE          := nonos-capsule-ramfs
CAPSULE_NAMESPACE        := systems.nonos.ramfs
CAPSULE_SERVICE_ENDPOINT := service:4096:ramfs
CAPSULE_REPLY_ENDPOINT   := reply:4097:endpoint.4294967297
# IPC | Memory | Crypto = 0x08 | 0x10 | 0x20 = 0x38
CAPSULE_REQUIRED_CAPS    := 0x38
CAPSULE_KERNEL_MIRROR    := src/fs/ramfs_capsule

CAPSULE_IPC_PEERS        := net.dns net.sockets power vfs_pool
CAPSULE_LABEL            := Files in memory
CAPSULE_SUMMARY          := Files in memory, gone when the machine turns off.
include nonos-mk/capsule.mk
