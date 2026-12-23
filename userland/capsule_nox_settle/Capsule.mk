# nox_settle: the chain reader and broadcaster for the meter, the wallet
# and the store. It holds no key: it reads views and logs, quotes
# intents, fetches release bytes and verifies their hash, and sends what a
# key holder signed. Every connection goes over Route::for_wallet(), the Nym
# mixnet or Tor, never Direct. IPC, Memory, Network, and
# Crypto for the randomness of nonos_tls.

CAPSULE_SLUG             := nox-settle
CAPSULE_HANDLE           := nox_settle
CAPSULE_DOMAIN           := systems.nonos
CAPSULE_DIR              := userland/capsule_nox_settle
CAPSULE_BIN_NAME         := nox_settle
CAPSULE_FEATURE          := nonos-capsule-nox-settle
CAPSULE_NAMESPACE        := systems.nonos.nox_settle
# 4962 to 4969 belong to the Linux guests; 5200 to 5207 are the market
# services'. The reply name is the kernel reply of this capsule
# endpoint, 0x1_0000_001C.
CAPSULE_SERVICE_ENDPOINT := service:5200:nox_settle
CAPSULE_REPLY_ENDPOINT   := reply:5201:endpoint.4294967332
# Network | IPC | Memory | Crypto = 0x04 | 0x08 | 0x10 | 0x20
CAPSULE_REQUIRED_CAPS    := 0x3C
CAPSULE_KERNEL_MIRROR    := src/userspace/capsule_nox_settle

# The development capsule set alone knows the local test chain (P5).
CAPSULE_DEV_CARGO_FEATURES := devnet,direct-route
# Debug on development images alone: a reply the kernel refused is
# said on the serial log there, and nowhere on a release image.
CAPSULE_DEV_OPTIONAL_CAPS := 0x100
CAPSULE_IPC_PEERS        := app.* crypto_pool installer market.index net.anon net.dns net.sockets net.socks5 nox_probe payment policy power vfs_pool
CAPSULE_LABEL            := Wallet payments
CAPSULE_SUMMARY          := Reads the chain and sends payments for the wallet.
CAPSULE_NEEDS            := net.sockets
include nonos-mk/capsule.mk
