# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# records: the platform-records probe (docs/platform/records.md). Init starts
# it once at boot on the records profile, after the network stack; it takes
# the loopback, virtio-net and storage figures, prints a [RECORD] line for
# each on the serial line and exits. tools/nonos-records reads the lines.

CAPSULE_SLUG             := records
CAPSULE_HANDLE           := records.probe
CAPSULE_DOMAIN           := systems.nonos
CAPSULE_DIR              := userland/capsule_records
CAPSULE_BIN_NAME         := records
CAPSULE_FEATURE          := nonos-capsule-records
CAPSULE_NAMESPACE        := systems.nonos.records.probe
CAPSULE_SERVICE_ENDPOINT := service:5238:records.probe
CAPSULE_REPLY_ENDPOINT   := reply:5239:endpoint.records.probe.reply
# Network | IPC | Memory | FileSystem | StreamImport
# = 0x4 | 0x8 | 0x10 | 0x40 | 0x400000000 = 0x40000005C. Network for
# its sockets through net.sockets; FileSystem for MkDataRead and StreamImport
# for MkDataFeed and MkDataRemove, the storage figures' file on the data
# volume. Debug (0x100) optional, for its lines: only a kernel built with
# capsule-serial-debug grants it, which the records profile keeps.
CAPSULE_REQUIRED_CAPS    := 0x40000005C
CAPSULE_OPTIONAL_CAPS    := 0x100
CAPSULE_KERNEL_MIRROR    := src/userspace/capsule_records
# A development capsule until the release signer enrols it: dev images only.
CAPSULE_DEV_ONLY         := 1

CAPSULE_IPC_PEERS        := net.sockets power
CAPSULE_LABEL            := Speed records
CAPSULE_SUMMARY          := Measures speed at boot for the published figures.
CAPSULE_NEEDS            := net.sockets disk
CAPSULE_KIND             := test
include nonos-mk/capsule.mk
