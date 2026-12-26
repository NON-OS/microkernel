# net_sockets: POSIX-shape socket multiplexer. Routes per-handle
# operations to the right transport capsule (TCP / UDP) and the
# DNS resolver. IPC + Memory + Network; public clients still enter here.

CAPSULE_SLUG             := net-sockets
CAPSULE_HANDLE           := net.sockets
CAPSULE_DOMAIN           := systems.nonos
CAPSULE_DIR              := userland/capsule_net_sockets
CAPSULE_BIN_NAME         := net_sockets
CAPSULE_FEATURE          := nonos-capsule-net-sockets
CAPSULE_NAMESPACE        := systems.nonos.net.sockets
CAPSULE_SERVICE_ENDPOINT := service:4460:net.sockets
CAPSULE_REPLY_ENDPOINT   := reply:4461:endpoint.net.sockets.reply
CAPSULE_REQUIRED_CAPS    := 0x0001c
# Debug, granted only by a build that compiles `capsule-serial-debug`: the
# kernel mirror folds it in through serial_debug_cap().
CAPSULE_OPTIONAL_CAPS    := 0x100
CAPSULE_KERNEL_MIRROR    := src/userspace/capsule_net_sockets

CAPSULE_IPC_PEERS        := app.* net.anon net.dns net.nym net.socks5 net.tcp net.udp nsh.front policy power vfs_pool
# Direct, the route that leaves in the clear: the development set alone.
CAPSULE_DEV_CARGO_FEATURES := devnet,direct-route,recon-lab-route

CAPSULE_LABEL            := App connections
CAPSULE_SUMMARY          := Gives programs their network connections.
CAPSULE_WITHOUT          := no app would reach the network
CAPSULE_NEEDS            := net.tcp net.udp net.dns
include nonos-mk/capsule.mk
