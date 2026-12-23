# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# ocaml-test: chosen tests of the testsuite of the pinned OCaml release,
# compiled ahead by the cross ocamlopt of userland/nonos_ocaml for the
# NONOS C library into one program with their reference outputs carried
# inside, run one test a case by its own runner (userland/nonos_ocaml/suite).
# Run from the Terminal: `ocaml-test`, `ocaml-test resume` after a batch or
# a case that ended the process, or `ocaml-test N` from case N. A
# development tool alone: only a development seal signs it, with the
# throwaway keys of that image, and no release image carries it. It may
# hold Debug so its records reach the serial console, where a boot lane
# reads them.

CAPSULE_DEV_ONLY           := 1
CAPSULE_SLUG               := ocaml-test
CAPSULE_HANDLE             := ocaml-test
CAPSULE_DIR                := userland/capsule_ocaml_test
CAPSULE_BIN_NAME           := ocaml-test
CAPSULE_DOMAIN             := systems.nonos
CAPSULE_NAMESPACE          := systems.nonos.tool.ocaml-test
CAPSULE_SERVICE_ENDPOINT   := service:5254:tool.ocaml-test
CAPSULE_REPLY_ENDPOINT     := reply:5255:endpoint.tool.ocaml-test.reply
# CoreExec | IPC | Memory | FileSystem: the runner writes the carried
# reference outputs, the output of each case and its place under /tmp; no
# network.
CAPSULE_REQUIRED_CAPS      := 0x59
# Debug, for the serial console.
CAPSULE_OPTIONAL_CAPS      := 0x100
CAPSULE_CAPS_CEILING       := 0x159
CAPSULE_FEATURE            := nonos-capsule-ocaml-test
# Built for the machine the user target names, each into a directory of its
# own; a machine with no port stops build.sh.
OCAML_TEST_ARCH            := $(firstword $(subst -, ,$(or $(NONOS_USER_TARGET),x86_64-nonos-user)))
OCAML_TEST_SUFFIX          := $(if $(filter x86_64,$(OCAML_TEST_ARCH)),,-$(OCAML_TEST_ARCH))
OCAML_TEST_OUT             := target/upstream-ocaml-test$(OCAML_TEST_SUFFIX)
OCAML_TEST_MUSL            := target/nonos_musl$(OCAML_TEST_SUFFIX)
CAPSULE_PREBUILT_BIN       := $(OCAML_TEST_OUT)/bin/ocaml-test
CAPSULE_METADATA           := OCaml test suite, OCaml on the NONOS C library

CAPSULE_IPC_PEERS          := vfs_pool
CAPSULE_LABEL            := OCaml tests
CAPSULE_SUMMARY          := Runs the test suite of OCaml.
CAPSULE_KIND             := test
include nonos-mk/capsule.mk

# The make build of the program the Nix build makes in capsules.nix: the C
# library, then the cross compiler (userland/nonos_ocaml/build.sh fetches
# and checks the pinned release, builds it for the build machine and then
# as a cross compiler, and keeps each object and program only once
# nonos-native-check holds them), then ocaml-test with it
# (userland/nonos_ocaml/suite/build.sh).
$(OCAML_TEST_OUT)/ocaml/cross/bin/ocamlopt.opt: $(OCAML_TEST_MUSL)/nonos-cc userland/nonos_ocaml/build.sh \
		userland/nonos_ocaml/host.sh userland/nonos_ocaml/configure.args userland/nonos_ocaml/hello.ml \
		$(wildcard tools/nonos_ocaml/*.py)
	NONOS_MUSL=$(OCAML_TEST_MUSL) bash userland/nonos_ocaml/build.sh $(OCAML_TEST_OUT)/ocaml $(OCAML_TEST_ARCH)

$(OCAML_TEST_OUT)/bin/ocaml-test: $(OCAML_TEST_OUT)/ocaml/cross/bin/ocamlopt.opt $(wildcard userland/nonos_ocaml/suite/*) \
		userland/nonos_ruby/suite/unpack.h userland/nonos_perl/suite/place.h tools/nonos_ruby/pack.py
	NONOS_MUSL=$(OCAML_TEST_MUSL) bash userland/nonos_ocaml/suite/build.sh $(OCAML_TEST_OUT)/ocaml $(OCAML_TEST_ARCH)
	mkdir -p $(@D) && cp $(OCAML_TEST_OUT)/ocaml/bin/ocaml-test $@
