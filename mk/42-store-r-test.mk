# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later

# The pack of r-test (userland/capsule_r_test).
#
# The pack r-test places before its first case: the library, etc and share
# of the R home and the test files with their .Rout.save, one file, apart
# from the program: the kernel loads no program image over 16 MiB, and the
# program links the whole of R.
# It is read-only data far past what the store loads, so it never rides
# in the store: the seal of a development image whose kernel names r-test
# (nonos-capsule-r-test) lays it in the NONOS-TOOLS region as the bundle
# r-test, served at /toolchains/r-test/r-test.pack, each chunk held to
# the root the kernel bakes (tools/nonos_seal/test_region.py). A make
# lane lays no region, so it carries no pack.
NONOS_STORE_R_TEST_ENTRIES := \
		--entry /toolchains/r-test/r-test.pack=target/upstream-r-test/share/r-test.pack

target/upstream-r-test/share/r-test.pack: target/upstream-r-test/bin/r-test

