# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# java-test: the Java runtime of userland/nonos_java (OpenJDK 25, the Zero
# VM on the NONOS C library) as one program, the static launcher with the
# main of userland/nonos_java/suite/runner.c, which places the runtime
# image and the suite from /toolchains/java-test/java-test.pack and starts
# the VM on them. Run from the Terminal: `java-test` (java -version, Hello
# and the jtreg tier 1 runs), `java-test resume`, `java-test N`, and
# `java-test kotlin [N | resume]` (kotlin-test of userland/nonos_kotlin). A
# development tool alone: only a development seal signs it, with the
# throwaway keys of that image, and no release image carries it. It may
# hold Debug so its records reach the serial console, where a boot lane
# reads them.

CAPSULE_DEV_ONLY           := 1
CAPSULE_SLUG               := java-test
CAPSULE_HANDLE             := java-test
CAPSULE_DIR                := userland/capsule_java_test
CAPSULE_BIN_NAME           := java-test
CAPSULE_DOMAIN             := systems.nonos
CAPSULE_NAMESPACE          := systems.nonos.tool.java-test
CAPSULE_SERVICE_ENDPOINT   := service:5258:tool.java-test
CAPSULE_REPLY_ENDPOINT     := reply:5259:endpoint.tool.java-test.reply
# CoreExec | IPC | Memory | FileSystem: the VM, its threads and heap; the
# pack read from the store, the files placed under /tmp and the place of the
# run; no network.
CAPSULE_REQUIRED_CAPS      := 0x59
# Debug, for the serial console.
CAPSULE_OPTIONAL_CAPS      := 0x100
CAPSULE_CAPS_CEILING       := 0x159
CAPSULE_FEATURE            := nonos-capsule-java-test
# x86_64 alone: the JDK of userland/nonos_java has no other port yet.
JAVA_TEST_OUT              := target/upstream-java-test
CAPSULE_PREBUILT_BIN       := $(JAVA_TEST_OUT)/bin/java-test
CAPSULE_METADATA           := Java runtime tests, OpenJDK Zero VM on the NONOS C library

CAPSULE_IPC_PEERS          := vfs_pool
CAPSULE_LABEL            := Java tests
CAPSULE_SUMMARY          := Runs tests of the Java runtime.
CAPSULE_KIND             := test
include nonos-mk/capsule.mk

# The make build of what the Nix build makes in capsules.nix: the C library
# and libc++, the JDK on them (userland/nonos_java/build.sh, long: two jobs,
# and it stops under 12 GB of free disk), kotlin-test, then java-test and
# its pack (userland/nonos_java/suite/build.sh). The seal lays the pack in
# NONOS-TOOLS, the bundle java-test (mk/42-store-java-test.mk).
$(JAVA_TEST_OUT)/bin/java-test: target/nonos_musl/nonos-cc userland/nonos_java/build.sh \
		$(wildcard userland/nonos_java/*.sh userland/nonos_java/patches/* userland/nonos_java/suite/*) \
		$(wildcard tools/nonos_java/*.py userland/nonos_kotlin/suite/*.kt) userland/nonos_ruby/suite/unpack.h
	NONOS_SYSROOT=target/nonos_musl/sysroot userland/nonos_libcxx/build.sh target/nonos_libcxx x86_64
	bash userland/nonos_java/build.sh $(JAVA_TEST_OUT)/java
	bash userland/nonos_kotlin/build.sh $(JAVA_TEST_OUT)/kotlin
	NONOS_KOTLIN_IMAGE=$(JAVA_TEST_OUT)/kotlin/image bash userland/nonos_java/suite/build.sh $(JAVA_TEST_OUT)/java
	mkdir -p $(@D) $(JAVA_TEST_OUT)/share
	cp $(JAVA_TEST_OUT)/java/bin/java-test $@
	cp $(JAVA_TEST_OUT)/java/share/java-test.pack $(JAVA_TEST_OUT)/share/java-test.pack
