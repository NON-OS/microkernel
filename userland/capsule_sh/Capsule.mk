# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# sh: /bin/sh, the shell a C program popen and system start, running the
# The command language of Terminal (userland/nonos_shell). libc-test
# functional/popen runs it (release row O-R2). A development test: a
# the store of development image carries it with the other development tests.

CAPSULE_BUILD_STD          := std,panic_abort

CAPSULE_SLUG               := sh
CAPSULE_HANDLE             := tool.sh
CAPSULE_DOMAIN             := systems.nonos
CAPSULE_DIR                := userland/capsule_sh
CAPSULE_BIN_NAME           := sh
CAPSULE_NAMESPACE          := systems.nonos.tool.sh
CAPSULE_SERVICE_ENDPOINT   := service:5236:tool.sh
CAPSULE_REPLY_ENDPOINT     := reply:5237:endpoint.tool.sh.reply
# CoreExec | Memory | IPC | FileSystem: it runs its script and reads the
# files a builtin names (diff), over the vfs service.
CAPSULE_REQUIRED_CAPS      := 0x59
# A development test: only a development seal enrolls it, and its files reach
# the store of only a development image.
CAPSULE_DEV_ONLY           := 1

CAPSULE_IPC_PEERS          := attest vfs_pool
CAPSULE_SUMMARY          := A small shell, to test how tools start.
CAPSULE_KIND             := test
include nonos-mk/capsule.mk
