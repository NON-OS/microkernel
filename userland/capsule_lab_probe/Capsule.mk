# lab_probe: a lab build check of net.raw. Opens one raw socket, sends a
# TCP SYN to a few ports of the host of the lab, reads back what the lab card
# heard, and says on the serial line which ports answered open or closed and
# that nothing it captured came from outside the lab. Development images only.
CAPSULE_SLUG             := lab-probe
CAPSULE_HANDLE           := lab.probe
CAPSULE_DOMAIN           := systems.nonos
CAPSULE_DIR              := userland/capsule_lab_probe
CAPSULE_BIN_NAME         := lab_probe
CAPSULE_FEATURE          := nonos-capsule-lab-probe
CAPSULE_NAMESPACE        := systems.nonos.lab.probe
CAPSULE_SERVICE_ENDPOINT := service:4454:lab.probe
CAPSULE_REPLY_ENDPOINT   := reply:4455:endpoint.lab.probe.reply
# CoreExec|IPC|Memory|RawNetInject|RawNetCapture: both raw bits for its
# socket; only a lab kernel keeps them. Debug, for its serial lines, is
# optional.
CAPSULE_REQUIRED_CAPS    := 0xC00000000019
CAPSULE_OPTIONAL_CAPS    := 0x100
CAPSULE_KERNEL_MIRROR    := src/userspace/capsule_lab_probe
CAPSULE_DEV_ONLY         := 1

CAPSULE_IPC_PEERS        := net.dns net.raw net.sockets power vfs_pool
CAPSULE_LABEL            := Lab network probe
CAPSULE_SUMMARY          := Checks that raw sockets work on a lab network.
CAPSULE_NEEDS            := net.raw
CAPSULE_KIND             := test
include nonos-mk/capsule.mk
