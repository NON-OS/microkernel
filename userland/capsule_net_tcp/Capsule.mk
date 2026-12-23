# net_tcp: TCP transport. Stateful, IP-class consumer. Talks to
# `capsule_net_ip` to send and receive segments; serves the
# `net.tcp` endpoint upstream. IPC + Memory + Network caps; the
# key its initial sequence numbers are derived under comes from CryptoRandom,
# which needs no capability.

CAPSULE_SLUG             := net-tcp
CAPSULE_HANDLE           := net.tcp
CAPSULE_DOMAIN           := systems.nonos
CAPSULE_DIR              := userland/capsule_net_tcp
CAPSULE_BIN_NAME         := net_tcp
CAPSULE_FEATURE          := nonos-capsule-net-tcp
CAPSULE_NAMESPACE        := systems.nonos.net.tcp
CAPSULE_SERVICE_ENDPOINT := service:4430:net.tcp
CAPSULE_REPLY_ENDPOINT   := reply:4431:endpoint.net.tcp.reply
CAPSULE_REQUIRED_CAPS    := 0x0001c
CAPSULE_CARGO_FEATURES   :=
CAPSULE_KERNEL_MIRROR    := src/userspace/capsule_net_tcp

CAPSULE_IPC_PEERS        := net.dns net.ip net.sockets power vfs_pool
CAPSULE_LABEL            := TCP alone
CAPSULE_SUMMARY          := TCP connections (only without net-core).
CAPSULE_NEEDS            := net.ip
CAPSULE_IDLE_BESIDE      := net-core
include nonos-mk/capsule.mk
