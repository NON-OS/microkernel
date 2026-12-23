# net_dns: DNS resolver. UDP client over `capsule_net_udp`. Caches
# answers, exposes the `net.dns` endpoint. IPC + Memory + Network; its
# query ids come from CryptoRandom, which needs no capability.

CAPSULE_SLUG             := net-dns
CAPSULE_HANDLE           := net.dns
CAPSULE_DOMAIN           := systems.nonos
CAPSULE_DIR              := userland/capsule_net_dns
CAPSULE_BIN_NAME         := net_dns
CAPSULE_FEATURE          := nonos-capsule-net-dns
CAPSULE_NAMESPACE        := systems.nonos.net.dns
CAPSULE_SERVICE_ENDPOINT := service:4450:net.dns
CAPSULE_REPLY_ENDPOINT   := reply:4451:endpoint.net.dns.reply
CAPSULE_REQUIRED_CAPS    := 0x0001c
CAPSULE_KERNEL_MIRROR    := src/userspace/capsule_net_dns

CAPSULE_IPC_PEERS        := app.* net.dhcp.client net.sockets net.udp policy power vfs_pool
# Direct, the route that leaves in the clear: the development set alone.
CAPSULE_DEV_CARGO_FEATURES := direct-route

CAPSULE_LABEL            := Names alone
CAPSULE_SUMMARY          := Looks up names (only without net-core).
CAPSULE_NEEDS            := net.udp
CAPSULE_IDLE_BESIDE      := net-core
include nonos-mk/capsule.mk
