# net_nym: mixnet privacy capsule above net.tcp. It owns gateway
# streams, cover traffic and userland crypto-backed packet sealing.

CAPSULE_SLUG             := net-nym
CAPSULE_HANDLE           := net.nym
CAPSULE_DOMAIN           := systems.nonos
CAPSULE_DIR              := userland/capsule_net_nym
CAPSULE_BIN_NAME         := net_nym
CAPSULE_FEATURE          := nonos-capsule-net-nym
CAPSULE_NAMESPACE        := systems.nonos.net.nym
CAPSULE_SERVICE_ENDPOINT := service:4470:net.nym
CAPSULE_REPLY_ENDPOINT   := reply:4471:endpoint.net.nym.reply
CAPSULE_REQUIRED_CAPS    := 0x0003c
# Debug, granted only by a build that compiles `capsule-serial-debug`: the
# kernel mirror folds it in through serial_debug_cap().
CAPSULE_OPTIONAL_CAPS    := 0x100
CAPSULE_KERNEL_MIRROR    := src/userspace/capsule_net_nym

CAPSULE_IPC_PEERS        := app.city attest crypto_pool net.anon net.dhcp.client net.dns net.sockets net.tcp power vfs_pool
CAPSULE_LABEL            := Nym
CAPSULE_SUMMARY          := Sends traffic through the Nym mixnet.
CAPSULE_WITHOUT          := nothing would go through Nym
CAPSULE_NEEDS            := net.tcp
include nonos-mk/capsule.mk
