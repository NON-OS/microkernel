# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# echo: the program libc-test functional/spawn starts with posix_spawnp
# (release row O-R2), found as /capsules/echo. A development test: a
# the store of development image carries it with the other development tests.

CAPSULE_BUILD_STD          := std,panic_abort

CAPSULE_SLUG               := echo
CAPSULE_HANDLE             := tool.echo
CAPSULE_DOMAIN             := systems.nonos
CAPSULE_DIR                := userland/capsule_echo
CAPSULE_BIN_NAME           := echo
CAPSULE_NAMESPACE          := systems.nonos.tool.echo
CAPSULE_SERVICE_ENDPOINT   := service:5234:tool.echo
CAPSULE_REPLY_ENDPOINT     := reply:5235:endpoint.tool.echo.reply
# CoreExec | Memory | IPC: it writes its arguments to the stream its parent set;
# IPC is what registering its service endpoint at spawn asks.
CAPSULE_REQUIRED_CAPS      := 0x19
# A development test: only a development seal enrolls it, and its files reach
# the store of only a development image.
CAPSULE_DEV_ONLY           := 1
CAPSULE_IPC_PEERS          := vfs_pool

CAPSULE_SUMMARY          := Prints its arguments, to test how tools start.
CAPSULE_KIND             := test
include nonos-mk/capsule.mk
