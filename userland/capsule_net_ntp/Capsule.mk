# net_ntp: SNTP time-sync client. UDP client over `capsule_net_udp`.
# Validates replies and adjusts the kernel clock via MkTimeAdjust.

CAPSULE_SLUG             := net-ntp
CAPSULE_HANDLE           := net.ntp.client
CAPSULE_DOMAIN           := systems.nonos
CAPSULE_DIR              := userland/capsule_net_ntp
CAPSULE_BIN_NAME         := net_ntp
CAPSULE_FEATURE          := nonos-capsule-net-ntp
CAPSULE_NAMESPACE        := systems.nonos.net.ntp.client
CAPSULE_SERVICE_ENDPOINT := service:4482:net.ntp.client
CAPSULE_REPLY_ENDPOINT   := reply:4483:endpoint.net.ntp.client.reply
CAPSULE_REQUIRED_CAPS    := 0x40001C
# Debug, granted only by a build that compiles `capsule-serial-debug`: the
# kernel mirror folds it in through serial_debug_cap().
CAPSULE_OPTIONAL_CAPS    := 0x100
CAPSULE_KERNEL_MIRROR    := src/userspace/capsule_net_ntp

CAPSULE_IPC_PEERS        := app.* net.anon net.dns net.sockets net.socks5 net.udp policy power vfs_pool
# Direct, the route that leaves in the clear: the development set alone.
CAPSULE_DEV_CARGO_FEATURES := direct-route

CAPSULE_LABEL            := Network time alone
CAPSULE_SUMMARY          := Sets the clock from the network without net-core.
CAPSULE_NEEDS            := net.udp
CAPSULE_IDLE_BESIDE      := net-core
include nonos-mk/capsule.mk
