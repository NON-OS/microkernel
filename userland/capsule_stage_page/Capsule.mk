# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# stage_page: the image of one page, which the ADR 0004 stage tests of
# capsule_attack ask the installer to load, nine in a second for the rate,
# found as /capsules/stage_page. Its whole ELF fits in 4 096 bytes
# (src/main.rs) and it exits at once. A development test: the store of the
# stage lane alone carries it (mk/43-store-stage.mk).
CAPSULE_BUILD_STD          := core
CAPSULE_SLUG               := stage-page
CAPSULE_HANDLE             := test.stage_page
CAPSULE_DOMAIN             := systems.nonos
CAPSULE_DIR                := userland/capsule_stage_page
CAPSULE_BIN_NAME           := stage_page
CAPSULE_NAMESPACE          := systems.nonos.test.stage_page
CAPSULE_SERVICE_ENDPOINT   := service:5286:test.stage_page
CAPSULE_REPLY_ENDPOINT     := reply:5287:endpoint.test.stage_page.reply
# Two more pairs, so a load can start while an earlier copy is still ending.
CAPSULE_INSTANCE_ENDPOINTS := service:5288:test.stage_page.1 reply:5289:endpoint.test.stage_page.1.reply \
                              service:5290:test.stage_page.2 reply:5291:endpoint.test.stage_page.2.reply
# CoreExec | IPC | Memory: what any spawn asks, within an open parent.
CAPSULE_REQUIRED_CAPS      := 0x19
# A development test: only a development seal enrolls it, and its files reach
# the store of only a development image.
CAPSULE_DEV_ONLY           := 1
CAPSULE_IPC_PEERS        :=
CAPSULE_SUMMARY          := A one page program for the test of staged loading.
CAPSULE_KIND             := test
include nonos-mk/capsule.mk
