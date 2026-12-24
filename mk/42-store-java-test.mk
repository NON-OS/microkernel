# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later

# The pack of java-test (userland/capsule_java_test).
#
# The pack java-test places before it starts the VM: the runtime image and
# the suite, one file, apart from the program: the kernel loads no program
# image over 16 MiB, the program links the whole VM, and the lib/modules of
# the image alone is over 13 MiB.
# It is read-only data far past what the store loads, so it never rides
# in the store: the seal of a development image whose kernel names
# java-test (nonos-capsule-java-test) lays it in the NONOS-TOOLS region as
# the bundle java-test, served at /toolchains/java-test/java-test.pack,
# each chunk held to the root the kernel bakes
# (tools/nonos_seal/test_region.py). A make lane lays no region, so it
# carries no pack.
NONOS_STORE_JAVA_TEST_ENTRIES := \
		--entry /toolchains/java-test/java-test.pack=target/upstream-java-test/share/java-test.pack

target/upstream-java-test/share/java-test.pack: target/upstream-java-test/bin/java-test

