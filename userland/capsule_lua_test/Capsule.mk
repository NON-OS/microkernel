# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# lua-test: the Lua interpreter of the pinned release, built by nonos-cc on
# the NONOS C library (userland/nonos_lua), with the official Lua test suite
# carried inside and run one file a case by its own runner
# (userland/nonos_lua/suite). Run from the Terminal: `lua-test`, `lua-test
# resume` after a batch or a file that ended the process, or `lua-test N`
# from case N. A development tool alone: only a development seal signs it,
# with the throwaway keys of that image, and no release image carries it. It
# may hold Debug so its records reach the serial console, where a boot lane
# reads them.

CAPSULE_DEV_ONLY           := 1
CAPSULE_SLUG               := lua-test
CAPSULE_HANDLE             := lua-test
CAPSULE_DIR                := userland/capsule_lua_test
CAPSULE_BIN_NAME           := lua-test
CAPSULE_DOMAIN             := systems.nonos
CAPSULE_NAMESPACE          := systems.nonos.tool.lua-test
CAPSULE_SERVICE_ENDPOINT   := service:5244:tool.lua-test
CAPSULE_REPLY_ENDPOINT     := reply:5245:endpoint.tool.lua-test.reply
# CoreExec | IPC | Memory | FileSystem: the runner writes the suite and its
# place under /tmp and the suite makes its own files there; no network.
CAPSULE_REQUIRED_CAPS      := 0x59
# Debug, for the serial console.
CAPSULE_OPTIONAL_CAPS      := 0x100
CAPSULE_CAPS_CEILING       := 0x159
CAPSULE_FEATURE            := nonos-capsule-lua-test
# Built for the machine the user target names, each into a directory of its
# own; a machine with no port stops build.sh.
LUA_TEST_ARCH              := $(firstword $(subst -, ,$(or $(NONOS_USER_TARGET),x86_64-nonos-user)))
LUA_TEST_SUFFIX            := $(if $(filter x86_64,$(LUA_TEST_ARCH)),,-$(LUA_TEST_ARCH))
LUA_TEST_OUT               := target/upstream-lua-test$(LUA_TEST_SUFFIX)
LUA_TEST_MUSL              := target/nonos_musl$(LUA_TEST_SUFFIX)
CAPSULE_PREBUILT_BIN       := $(LUA_TEST_OUT)/bin/lua-test
CAPSULE_METADATA           := Lua test suite, Lua on the NONOS C library

CAPSULE_IPC_PEERS          := vfs_pool
CAPSULE_LABEL            := Lua tests
CAPSULE_SUMMARY          := Runs the test suite of Lua.
CAPSULE_KIND             := test
include nonos-mk/capsule.mk

# The make build of the binary the Nix build makes in capsules.nix: the C
# library, then Lua and the runner (userland/nonos_lua/build.sh fetches and
# checks the pinned Lua release and its test suite, and keeps the program
# only once check-built.sh holds it to the NONOS C library).
$(LUA_TEST_OUT)/bin/lua-test: $(LUA_TEST_MUSL)/nonos-cc userland/nonos_lua/build.sh \
		userland/nonos_lua/check-object.sh userland/nonos_lua/check-built.sh \
		$(wildcard userland/nonos_lua/suite/*.[ch] userland/nonos_lua/suite/*.lua) \
		userland/nonos_lua/suite/cases.txt $(wildcard tools/nonos_lua/*.py)
	NONOS_MUSL=$(LUA_TEST_MUSL) userland/nonos_lua/build.sh $(LUA_TEST_OUT)/build $(LUA_TEST_ARCH)
	mkdir -p $(@D) && cp $(LUA_TEST_OUT)/build/lua-test $@
