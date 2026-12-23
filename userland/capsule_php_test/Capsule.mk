# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# php-test: the php of the pinned release, built by nonos-cc on the NONOS
# C library (userland/nonos_php), with chosen tests of its source tree and
# the helpers they read carried inside, run one .phpt a case, each script
# in a PHP engine of its own, by its own runner (userland/nonos_php/suite).
# Run from the Terminal: `php-test`, `php-test resume` after a batch or a
# case that ended the process, or `php-test N` from case N. A development
# tool alone: only a development seal signs it, with the throwaway keys of
# that image, and no release image carries it. It may hold Debug so its
# records reach the serial console, where a boot lane reads them.

CAPSULE_DEV_ONLY           := 1
CAPSULE_SLUG               := php-test
CAPSULE_HANDLE             := php-test
CAPSULE_DIR                := userland/capsule_php_test
CAPSULE_BIN_NAME           := php-test
CAPSULE_DOMAIN             := systems.nonos
CAPSULE_NAMESPACE          := systems.nonos.tool.php-test
CAPSULE_SERVICE_ENDPOINT   := service:5252:tool.php-test
CAPSULE_REPLY_ENDPOINT     := reply:5253:endpoint.tool.php-test.reply
# CoreExec | IPC | Memory | FileSystem: the runner writes the carried files
# and its place under /tmp and the tests make their own files there; no
# network.
CAPSULE_REQUIRED_CAPS      := 0x59
# Debug, for the serial console.
CAPSULE_OPTIONAL_CAPS      := 0x100
CAPSULE_CAPS_CEILING       := 0x159
CAPSULE_FEATURE            := nonos-capsule-php-test
# Built for the machine the user target names, each into a directory of its
# own; a machine with no port stops build.sh.
PHP_TEST_ARCH              := $(firstword $(subst -, ,$(or $(NONOS_USER_TARGET),x86_64-nonos-user)))
PHP_TEST_SUFFIX            := $(if $(filter x86_64,$(PHP_TEST_ARCH)),,-$(PHP_TEST_ARCH))
PHP_TEST_OUT               := target/upstream-php-test$(PHP_TEST_SUFFIX)
PHP_TEST_MUSL              := target/nonos_musl$(PHP_TEST_SUFFIX)
CAPSULE_PREBUILT_BIN       := $(PHP_TEST_OUT)/bin/php-test
CAPSULE_METADATA           := PHP test suite, PHP on the NONOS C library

CAPSULE_IPC_PEERS          := vfs_pool
CAPSULE_LABEL            := PHP tests
CAPSULE_SUMMARY          := Runs the test suite of PHP.
CAPSULE_KIND             := test
include nonos-mk/capsule.mk

# The make build of the program the Nix build makes in capsules.nix: the C
# library, then php (userland/nonos_php/build.sh fetches and checks the
# pinned release and zlib, cross builds both, and keeps each object and the
# program only once nonos-native-check holds them), then php-test from that
# build (userland/nonos_php/suite/build.sh).
$(PHP_TEST_OUT)/php/php: $(PHP_TEST_MUSL)/nonos-cc userland/nonos_php/build.sh userland/nonos_php/zlib.sh \
		userland/nonos_php/configure.args userland/nonos_php/config.nonos $(wildcard tools/nonos_php/*.py)
	NONOS_MUSL=$(PHP_TEST_MUSL) bash userland/nonos_php/build.sh $(PHP_TEST_OUT)/php $(PHP_TEST_ARCH)

$(PHP_TEST_OUT)/bin/php-test: $(PHP_TEST_OUT)/php/php $(wildcard userland/nonos_php/suite/*) \
		userland/nonos_ruby/suite/unpack.h $(wildcard userland/nonos_perl/suite/*.h tools/nonos_ruby/pack.py)
	NONOS_MUSL=$(PHP_TEST_MUSL) bash userland/nonos_php/suite/build.sh $(PHP_TEST_OUT)/php $(PHP_TEST_ARCH)
	mkdir -p $(@D) && cp $(PHP_TEST_OUT)/php/bin/php-test $@
