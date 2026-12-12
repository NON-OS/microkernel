# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later

# The store of java-test (userland/capsule_java_test).
#
# The pack java-test places before it starts the VM: the runtime image and
# the suite, one file, apart from the program: the kernel loads no program
# image over 16 MiB, the program links the whole VM, and the lib/modules of
# the image alone is over 13 MiB.
# The seal of a development image packs it wherever the kernel names
# java-test (nonos-capsule-java-test, tools/nonos_seal/store.py); the QEMU
# disk and the stick carry it with NONOS_JAVA_TEST=1.
NONOS_STORE_JAVA_TEST_ENTRIES := \
		--entry /usr/lib/java-test.pack=target/upstream-java-test/share/java-test.pack

target/upstream-java-test/share/java-test.pack: target/upstream-java-test/bin/java-test

NONOS_STORE_ENTRIES += $(if $(NONOS_JAVA_TEST),$(NONOS_STORE_JAVA_TEST_ENTRIES))
$(QEMU_BLK_STORE_STAMP) nonos-mk-usb-img: $(if $(NONOS_JAVA_TEST),target/upstream-java-test/share/java-test.pack)
