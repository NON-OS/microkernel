# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# perl-test: the perl of the pinned release, built by nonos-cc on the NONOS
# C library (userland/nonos_perl), with chosen files of its test suite and
# the library they load carried inside, run one file of t/ a case, each in
# a perl of its own, by its own runner (userland/nonos_perl/suite). Run from
# the Terminal: `perl-test`, `perl-test resume` after a batch or a case that
# ended the process, or `perl-test N` from case N. A development tool alone:
# only a development seal signs it, with the throwaway keys of that image,
# and no release image carries it. It may hold Debug so its records reach
# the serial console, where a boot lane reads them.

CAPSULE_DEV_ONLY           := 1
CAPSULE_SLUG               := perl-test
CAPSULE_HANDLE             := perl-test
CAPSULE_DIR                := userland/capsule_perl_test
CAPSULE_BIN_NAME           := perl-test
CAPSULE_DOMAIN             := systems.nonos
CAPSULE_NAMESPACE          := systems.nonos.tool.perl-test
CAPSULE_SERVICE_ENDPOINT   := service:5250:tool.perl-test
CAPSULE_REPLY_ENDPOINT     := reply:5251:endpoint.tool.perl-test.reply
# CoreExec | IPC | Memory | FileSystem: the runner writes the carried files
# and its place under /tmp and the tests make their own files there; no
# network.
CAPSULE_REQUIRED_CAPS      := 0x59
# Debug, for the serial console.
CAPSULE_OPTIONAL_CAPS      := 0x100
CAPSULE_CAPS_CEILING       := 0x159
CAPSULE_FEATURE            := nonos-capsule-perl-test
# Built for the machine the user target names, each into a directory of its
# own; a machine with no port stops build.sh.
PERL_TEST_ARCH             := $(firstword $(subst -, ,$(or $(NONOS_USER_TARGET),x86_64-nonos-user)))
PERL_TEST_SUFFIX           := $(if $(filter x86_64,$(PERL_TEST_ARCH)),,-$(PERL_TEST_ARCH))
PERL_TEST_OUT              := target/upstream-perl-test$(PERL_TEST_SUFFIX)
PERL_TEST_MUSL             := target/nonos_musl$(PERL_TEST_SUFFIX)
CAPSULE_PREBUILT_BIN       := $(PERL_TEST_OUT)/bin/perl-test
CAPSULE_METADATA           := Perl test suite, Perl on the NONOS C library

CAPSULE_IPC_PEERS          := vfs_pool
CAPSULE_LABEL            := Perl tests
CAPSULE_SUMMARY          := Runs the test suite of Perl.
CAPSULE_KIND             := test
include nonos-mk/capsule.mk

# The make build of the program the Nix build makes in capsules.nix: the C
# library, then perl (userland/nonos_perl/build.sh fetches and checks the
# pinned release, builds the perl of the build machine the cross build
# needs, and keeps each program only once nonos-native-check holds it), then
# perl-test from that build (userland/nonos_perl/suite/build.sh).
$(PERL_TEST_OUT)/perl/perl: $(PERL_TEST_MUSL)/nonos-cc userland/nonos_perl/build.sh userland/nonos_perl/host.sh \
		userland/nonos_perl/nonos-config.sh userland/nonos_perl/config.nonos userland/nonos_perl/config.aarch64 \
		userland/nonos_perl/nonos.mk userland/nonos_perl/ext.list $(wildcard tools/nonos_perl/*.py)
	NONOS_MUSL=$(PERL_TEST_MUSL) bash userland/nonos_perl/build.sh $(PERL_TEST_OUT)/perl $(PERL_TEST_ARCH)

$(PERL_TEST_OUT)/bin/perl-test: $(PERL_TEST_OUT)/perl/perl $(wildcard userland/nonos_perl/suite/*) \
		userland/nonos_ruby/suite/unpack.h $(wildcard tools/nonos_ruby/pack.py tools/nonos_ruby/carry.py)
	NONOS_MUSL=$(PERL_TEST_MUSL) bash userland/nonos_perl/suite/build.sh $(PERL_TEST_OUT)/perl $(PERL_TEST_ARCH)
	mkdir -p $(@D) && cp $(PERL_TEST_OUT)/perl/bin/perl-test $@
