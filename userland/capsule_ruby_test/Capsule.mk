# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# ruby-test: CRuby of the pinned release, built by nonos-ruby-cc on the NONOS
# C library (userland/nonos_ruby), with the bootstrap tests, a list of
# test/ruby files, the test/unit of the tree and the Ruby library carried
# inside, run one case at a time in one interpreter by its own runner
# (userland/nonos_ruby/suite). Run from the Terminal: `ruby-test`,
# `ruby-test resume` after a batch or a case that ended the process, or
# `ruby-test N` from case N. A development tool alone: only a development
# seal signs it, with the throwaway keys of that image, and no release image
# carries it. It may hold Debug so its records reach the serial console,
# where a boot lane reads them.

CAPSULE_DEV_ONLY           := 1
CAPSULE_SLUG               := ruby-test
CAPSULE_HANDLE             := ruby-test
CAPSULE_DIR                := userland/capsule_ruby_test
CAPSULE_BIN_NAME           := ruby-test
CAPSULE_DOMAIN             := systems.nonos
CAPSULE_NAMESPACE          := systems.nonos.tool.ruby-test
CAPSULE_SERVICE_ENDPOINT   := service:5248:tool.ruby-test
CAPSULE_REPLY_ENDPOINT     := reply:5249:endpoint.tool.ruby-test.reply
# CoreExec | IPC | Memory | FileSystem: the runner writes the carried files
# and its place under /tmp and the tests make their own files there; no
# network.
CAPSULE_REQUIRED_CAPS      := 0x59
# Debug, for the serial console.
CAPSULE_OPTIONAL_CAPS      := 0x100
CAPSULE_CAPS_CEILING       := 0x159
CAPSULE_FEATURE            := nonos-capsule-ruby-test
# Built for the machine the user target names, each into a directory of its
# own; a machine with no port stops build.sh.
RUBY_TEST_ARCH             := $(firstword $(subst -, ,$(or $(NONOS_USER_TARGET),x86_64-nonos-user)))
RUBY_TEST_SUFFIX           := $(if $(filter x86_64,$(RUBY_TEST_ARCH)),,-$(RUBY_TEST_ARCH))
RUBY_TEST_OUT              := target/upstream-ruby-test$(RUBY_TEST_SUFFIX)
RUBY_TEST_MUSL             := target/nonos_musl$(RUBY_TEST_SUFFIX)
CAPSULE_PREBUILT_BIN       := $(RUBY_TEST_OUT)/bin/ruby-test
CAPSULE_METADATA           := Ruby test suite, CRuby on the NONOS C library

CAPSULE_IPC_PEERS          := vfs_pool
CAPSULE_LABEL            := Ruby tests
CAPSULE_SUMMARY          := Runs the test suite of Ruby.
CAPSULE_KIND             := test
include nonos-mk/capsule.mk

# The make build of the program the Nix build makes in capsules.nix: the C
# library, then CRuby (userland/nonos_ruby/build.sh fetches and checks the
# pinned release and links every program with nonos-ruby-cc), then
# ruby-test from that build (userland/nonos_ruby/suite/build.sh).
$(RUBY_TEST_OUT)/build/bin/ruby: $(RUBY_TEST_MUSL)/nonos-cc userland/nonos_ruby/build.sh \
		userland/nonos_ruby/nonos-ruby-cc.in userland/nonos_ruby/config.site userland/nonos_ruby/ext.list \
		$(wildcard userland/nonos_ruby/patches/*.patch) $(wildcard tools/nonos_ruby/*.py)
	NONOS_MUSL=$(RUBY_TEST_MUSL) bash userland/nonos_ruby/build.sh $(RUBY_TEST_OUT)/build $(RUBY_TEST_ARCH)

$(RUBY_TEST_OUT)/bin/ruby-test: $(RUBY_TEST_OUT)/build/bin/ruby $(wildcard userland/nonos_ruby/suite/*) \
		userland/nonos_ruby/suite/cases.txt
	bash userland/nonos_ruby/suite/build.sh $(RUBY_TEST_OUT)/build $(RUBY_TEST_ARCH)
	mkdir -p $(@D) && cp $(RUBY_TEST_OUT)/build/bin/ruby-test $@
