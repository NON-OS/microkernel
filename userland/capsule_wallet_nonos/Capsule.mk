CAPSULE_SLUG             := wallet-nonos
CAPSULE_HANDLE           := app.nonos_wallet
CAPSULE_DOMAIN           := systems.nonos
CAPSULE_DIR              := userland/capsule_wallet_nonos
CAPSULE_BIN_NAME         := wallet_nonos
CAPSULE_FEATURE          := nonos-capsule-wallet-nonos
CAPSULE_NAMESPACE        := systems.nonos.app.nonos_wallet
CAPSULE_SERVICE_ENDPOINT := service:4734:app.nonos_wallet
CAPSULE_REPLY_ENDPOINT   := reply:4735:endpoint.app.nonos_wallet.reply
CAPSULE_INSTANCE_ENDPOINTS := service:4854:app.nonos_wallet.1 reply:4855:endpoint.app.nonos_wallet.1.reply service:4856:app.nonos_wallet.2 reply:4857:endpoint.app.nonos_wallet.2.reply
# CoreExec|Network|IPC|Memory|Crypto|FileSystem|GraphicsDisplayQuery|GraphicsSurfaceCreate
# FileSystem: the vault is saved and read through vfs (src/wallet/vault/vfs.rs),
# which serves only a holder of it.
# Network: only for net.socks5 and net.anon; the wallet opens no Direct socket.
# Keyring: its keys are generated, sealed and used in the keyring, which the
# kernel admits a sender to only with the bit (src/services/registry/policy.rs).
CAPSULE_REQUIRED_CAPS    := 0x1000187d
# Debug, granted only by a build that compiles `capsule-serial-debug`: the
# kernel mirror folds it in through serial_debug_cap(), for its [APP] log lines.
CAPSULE_OPTIONAL_CAPS    := 0x100
CAPSULE_KERNEL_MIRROR    := src/userspace/capsule_wallet_nonos

CAPSULE_IPC_PEERS        := app.* clipboard compositor crypto_pool desktop_shell input_router installer keyring market.index net.anon net.dns net.sockets net.socks5 nonos.shield nox_probe nox_settle payment policy power vfs_pool wm
# Direct, the route that leaves in the clear, and the network Local dev chain
# (P5): the development set alone.
CAPSULE_DEV_CARGO_FEATURES := dev-chain,direct-route

CAPSULE_LABEL            := Wallet
CAPSULE_SUMMARY          := A wallet for NOX and other coins.
CAPSULE_NEEDS            := compositor wm input_router keyring
CAPSULE_WANTS            := nox_settle
include nonos-mk/capsule.mk
