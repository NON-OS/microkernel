# net_raw: the raw sockets of a lab build. Sends client-built IPv4 packets on the
# lab card and hands back the frames it hears, to callers holding RawNetInject
# and RawNetCapture. Exposes the `net.raw` endpoint.
CAPSULE_SLUG             := net-raw
CAPSULE_HANDLE           := net.raw
CAPSULE_DOMAIN           := systems.nonos
CAPSULE_DIR              := userland/capsule_net_raw
CAPSULE_BIN_NAME         := net_raw
CAPSULE_FEATURE          := nonos-capsule-net-raw
CAPSULE_NAMESPACE        := systems.nonos.net.raw
CAPSULE_SERVICE_ENDPOINT := service:4452:net.raw
CAPSULE_REPLY_ENDPOINT   := reply:4453:endpoint.net.raw.reply
# CoreExec|IPC|Memory|RawNetInject|RawNetCapture: CoreExec for its spawn
# arguments (MkArgs); the raw bits light the privacy band raw network
# mark, and only a lab kernel lets net.raw keep them. Debug, for the
# [CAP-DENY] line a refused caller leaves (MkDebug), is optional, as for
# every capsule that only writes to the serial log.
CAPSULE_REQUIRED_CAPS    := 0xC00000000019
CAPSULE_OPTIONAL_CAPS    := 0x100
CAPSULE_KERNEL_MIRROR    := src/userspace/capsule_net_raw
# A lab build is a development one: no release lane signs or enrolls it.
CAPSULE_DEV_ONLY         := 1

CAPSULE_IPC_PEERS        := compositor driver.virtio_net1 net.dns net.sockets power vfs_pool
CAPSULE_LABEL            := Raw packets
CAPSULE_SUMMARY          := Raw packets on a lab network, for research alone.
include nonos-mk/capsule.mk
