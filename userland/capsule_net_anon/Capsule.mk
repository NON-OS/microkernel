# net_anon: onion routing privacy capsule above net.tcp. It owns relay
# link sessions, circuit crypto and directory state for the Tor
# network, and sits beside net_nym as the second onion transport.

CAPSULE_SLUG             := net-anon
CAPSULE_HANDLE           := net.anon
CAPSULE_DOMAIN           := systems.nonos
CAPSULE_DIR              := userland/capsule_net_anon
CAPSULE_BIN_NAME         := net_anon
CAPSULE_FEATURE          := nonos-capsule-net-anon
CAPSULE_NAMESPACE        := systems.nonos.net.anon
CAPSULE_SERVICE_ENDPOINT := service:4484:net.anon
CAPSULE_REPLY_ENDPOINT   := reply:4485:endpoint.net.anon.reply
# 0x03c and the optional Debug, named bit by bit, and every one of them is
# reached in the source:
#
#   0x004 Network   open sockets through net.tcp to relays and authorities
#   0x008 IPC       serve net.anon, and call net.tcp and the crypto pool
#   0x010 Memory    the 32 MiB heap a 3.4 MB consensus is inflated and parsed in
#   0x020 Crypto    SHA-256, HMAC, HKDF, X25519, Ed25519, RSA verify
#   0x100 Debug     the [ANON] bring-up markers on the serial log (optional)
#
# The same set as net-nym, which needs exactly these for the same reasons.
# Nothing here asks for FileSystem, Hardware or any graphics bit: this
# capsule never touches a device, a file or a surface.
CAPSULE_REQUIRED_CAPS    := 0x0003c
# Debug, granted only by a build that compiles `capsule-serial-debug`: the
# kernel mirror folds it in through serial_debug_cap().
CAPSULE_OPTIONAL_CAPS    := 0x100
CAPSULE_KERNEL_MIRROR    := src/userspace/capsule_net_anon
# Direct, which a development build may choose, and on which the directory
# may connect (src/manager/route_wait.rs); never set in a release build.
CAPSULE_DEV_CARGO_FEATURES := direct-route

CAPSULE_IPC_PEERS        := app.* attest crypto_pool net.dns net.nym net.sockets net.tcp policy power vfs_pool
CAPSULE_LABEL            := Tor
CAPSULE_SUMMARY          := Sends traffic through Tor.
CAPSULE_WITHOUT          := nothing would go through Tor
CAPSULE_NEEDS            := net.tcp crypto_pool
include nonos-mk/capsule.mk
