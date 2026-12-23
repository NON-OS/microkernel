# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# test262: QuickJS-ng run-test262 (userland/nonos_js/test262), the runner of
# the JavaScript conformance suite, native on the NONOS C library. A
# development tool: a development seal signs it with the rest of the dev
# set and no release carries it. The suite itself comes on a packages drive
# at /pkg (userland/nonos_js/test262/drive.sh).

CAPSULE_SLUG               := test262
CAPSULE_HANDLE             := test262
CAPSULE_DIR                := userland/capsule_test262
CAPSULE_BIN_NAME           := test262
CAPSULE_DOMAIN             := systems.nonos
CAPSULE_NAMESPACE          := systems.nonos.tool.test262
CAPSULE_SERVICE_ENDPOINT   := service:5220:tool.test262
CAPSULE_REPLY_ENDPOINT     := reply:5221:endpoint.tool.test262.reply
# CoreExec, IPC, Memory, FileSystem: the suite is read from /pkg through
# vfs_pool. Debug, optional, puts the result lines on the serial console.
CAPSULE_REQUIRED_CAPS      := 0x59
CAPSULE_OPTIONAL_CAPS      := 0x100
CAPSULE_CAPS_CEILING       := 0x159
# ProcessSpawn, for a development seal alone: the suite of QuickJS-ng runs
# std.popen and os.exec, as js may with its own optional ProcessSpawn. The
# kernel grants it on a development kernel (tool_capsules/dev_tools.rs,
# configure_embedded); never in a release catalogue.
CAPSULE_DEV_OPTIONAL_CAPS  := 0x100000000000
T262_ARCH                  := $(firstword $(subst -, ,$(or $(NONOS_USER_TARGET),x86_64-nonos-user)))
T262_SUFFIX                := $(if $(filter x86_64,$(T262_ARCH)),,-$(T262_ARCH))
T262_OUT                   := target/upstream-test262$(T262_SUFFIX)
T262_MUSL                  := target/nonos_musl$(T262_SUFFIX)
CAPSULE_PREBUILT_BIN       := $(T262_OUT)/bin/test262
CAPSULE_METADATA           := test262, QuickJS-ng run-test262 on the NONOS C library
CAPSULE_FEATURE            := nonos-capsule-test262
CAPSULE_DEV_ONLY           := 1

CAPSULE_IPC_PEERS          := vfs_pool
CAPSULE_LABEL            := JavaScript tests
CAPSULE_SUMMARY          := Runs the JavaScript conformance tests.
CAPSULE_KIND             := test
include nonos-mk/capsule.mk

$(T262_OUT)/bin/test262: $(T262_MUSL)/nonos-cc userland/nonos_js/test262/build.sh \
		$(wildcard userland/nonos_js/test262/patches/*)
	TEST262_DRIVE=0 CC=$(T262_MUSL)/nonos-cc userland/nonos_js/test262/build.sh $(T262_OUT)/build $(T262_ARCH)
	mkdir -p $(@D) && cp $(T262_OUT)/build/bin/run-test262 $@
