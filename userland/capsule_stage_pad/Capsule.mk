# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# stage_pad: the image of 16 MiB, the open bound, which the ADR 0004 stage
# tests of capsule_attack and capsule_spawn_proof ask the installer to load,
# found as /capsules/stage_pad. Its ELF is 4 096 pages of real bytes
# (src/main.rs) and it exits at once. A development test: the store of the
# stage lane alone carries it (mk/43-store-stage.mk).
CAPSULE_BUILD_STD          := core
CAPSULE_SLUG               := stage-pad
CAPSULE_HANDLE             := test.stage_pad
CAPSULE_DOMAIN             := systems.nonos
CAPSULE_DIR                := userland/capsule_stage_pad
CAPSULE_BIN_NAME           := stage_pad
CAPSULE_NAMESPACE          := systems.nonos.test.stage_pad
CAPSULE_SERVICE_ENDPOINT   := service:5280:test.stage_pad
CAPSULE_REPLY_ENDPOINT     := reply:5281:endpoint.test.stage_pad.reply
# Two more pairs, so a load can start while an earlier copy is still ending.
CAPSULE_INSTANCE_ENDPOINTS := service:5282:test.stage_pad.1 reply:5283:endpoint.test.stage_pad.1.reply \
                              service:5284:test.stage_pad.2 reply:5285:endpoint.test.stage_pad.2.reply
# CoreExec | IPC | Memory: what any spawn asks, within an open parent.
CAPSULE_REQUIRED_CAPS      := 0x19
# A development test: only a development seal enrolls it, and its files reach
# the store of only a development image.
CAPSULE_DEV_ONLY           := 1
CAPSULE_IPC_PEERS        :=
CAPSULE_SUMMARY          := A padding program for the test of staged loading.
CAPSULE_KIND             := test
include nonos-mk/capsule.mk
