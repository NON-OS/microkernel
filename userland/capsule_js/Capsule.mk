# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# js: the standalone JavaScript runtime (userland/nonos_js), QuickJS-ng
# qjs with its std and os modules on the NONOS C library. The capsule
# declaration only: the build is userland/nonos_js/build.sh. It is not yet
# included from mk/20-build.mk: a root-included capsule ships a committed,
# signed cert, manifest and trailer, which its publisher keys make, and the
# release the ceremony of the signer makes those (userland/nonos_js/README.md,
# "Signing").

CAPSULE_SLUG               := js
CAPSULE_HANDLE             := js
CAPSULE_DIR                := userland/capsule_js
CAPSULE_BIN_NAME           := js
CAPSULE_DOMAIN             := systems.nonos
CAPSULE_NAMESPACE          := systems.nonos.tool.js
CAPSULE_SERVICE_ENDPOINT   := service:5216:tool.js
CAPSULE_REPLY_ENDPOINT     := reply:5217:endpoint.tool.js.reply
# CoreExec | IPC | Memory | FileSystem: scripts read and write files.
CAPSULE_REQUIRED_CAPS      := 0x59
# Debug, for the serial console, and ProcessSpawn, for os.exec: a script
# that starts no program needs neither.
CAPSULE_OPTIONAL_CAPS      := 0x100000000100
CAPSULE_CAPS_CEILING       := 0x100000000159
# Built for the machine the user target names, the C library and js each
# into a directory of their own. A machine the C library has no port for
# stops its build, so this capsule is never built for one target as another.
JS_ARCH                    := $(firstword $(subst -, ,$(or $(NONOS_USER_TARGET),x86_64-nonos-user)))
JS_SUFFIX                  := $(if $(filter x86_64,$(JS_ARCH)),,-$(JS_ARCH))
JS_OUT                     := target/nonos_js$(JS_SUFFIX)
JS_MUSL                    := target/nonos_musl$(JS_SUFFIX)
CAPSULE_PREBUILT_BIN       := $(JS_OUT)/bin/js
CAPSULE_METADATA           := js, QuickJS-ng on the NONOS C library

CAPSULE_LABEL            := JavaScript
CAPSULE_SUMMARY          := Runs JavaScript programs.
CAPSULE_KIND             := runtime
include nonos-mk/capsule.mk

# The C library comes from its one rule in mk/24-nonos-musl.mk.
$(JS_OUT)/bin/js: $(JS_MUSL)/nonos-cc userland/nonos_js/build.sh $(wildcard userland/nonos_js/patches/*)
	NONOS_CC=$(JS_MUSL)/nonos-cc userland/nonos_js/build.sh $(JS_OUT) $(JS_ARCH)
