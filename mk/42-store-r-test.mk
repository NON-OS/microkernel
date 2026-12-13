# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later

# The store of r-test (userland/capsule_r_test).
#
# The pack r-test places before its first case: the library, etc and share
# of the R home and the test files with their .Rout.save, one file, apart
# from the program: the kernel loads no program image over 16 MiB, and the
# program links the whole of R.
# The seal of a development image packs it wherever the kernel names
# r-test (nonos-capsule-r-test, tools/nonos_seal/store.py); the QEMU disk
# and the stick carry it with NONOS_R_TEST=1.
NONOS_STORE_R_TEST_ENTRIES := \
		--entry /usr/lib/r-test.pack=target/upstream-r-test/share/r-test.pack

target/upstream-r-test/share/r-test.pack: target/upstream-r-test/bin/r-test

NONOS_STORE_ENTRIES += $(if $(NONOS_R_TEST),$(NONOS_STORE_R_TEST_ENTRIES))
$(QEMU_BLK_STORE_STAMP) nonos-mk-usb-img: $(if $(NONOS_R_TEST),target/upstream-r-test/share/r-test.pack)
