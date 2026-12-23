# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# stage_reaper: the broker kill of the ADR 0004 stage lane. It kills the
# installer, the one process that holds SpawnBroker, while the kernel
# stages a load of stage_pad for it, so the stage lane can read that the
# entry went to the drain (nonos-ci/attack_suite/stage_lines.py). Killing a
# process it did not start needs ProcessControl, which no other test capsule
# holds. A load is bounded by its parent (bound.rs), so the kernel starts it,
# under nonos-capsule-stage-reaper, which needs nonos-staged-load; only the
# stage lane builds it (mk/43-store-stage.mk) and no store carries it.
#
#   0x001    CoreExec        run at all
#   0x008    IPC             ask the installer for a load
#   0x010    Memory          the stack of the thread that asks
#   0x100    Debug           its lines
#   1 << 25  ProcessControl  MkKill of the installer, and its name in MkProcStat
CAPSULE_BUILD_STD          := core
CAPSULE_SLUG               := stage-reaper
CAPSULE_HANDLE             := test.stage_reaper
CAPSULE_DOMAIN             := systems.nonos
CAPSULE_DIR                := userland/capsule_stage_reaper
CAPSULE_BIN_NAME           := stage_reaper
CAPSULE_FEATURE            := nonos-capsule-stage-reaper
CAPSULE_NAMESPACE          := systems.nonos.test.stage_reaper
CAPSULE_SERVICE_ENDPOINT   := service:5292:test.stage_reaper
CAPSULE_REPLY_ENDPOINT     := reply:5293:endpoint.test.stage_reaper.reply
CAPSULE_REQUIRED_CAPS      := 0x2000019
CAPSULE_OPTIONAL_CAPS      := 0x100
CAPSULE_KERNEL_MIRROR      := src/userspace/capsule_stage_reaper
# A development test: only a development seal enrolls it.
CAPSULE_DEV_ONLY           := 1
CAPSULE_IPC_PEERS          := installer
CAPSULE_LABEL            := Half-loaded cleanup
CAPSULE_SUMMARY          := Checks that a half-loaded program is cleaned up.
CAPSULE_KIND             := test
include nonos-mk/capsule.mk
