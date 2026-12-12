/* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * The pack cc-test carries (tools/nonos_llvm/pack.py writes it), as read
 * only data between cc_test_pack and cc_test_pack_end. CC_TEST_PACK is its
 * path when this file is compiled (CMakeLists.txt, test/host.sh).
 */
#ifndef CC_TEST_PACK
#error "CC_TEST_PACK names the pack file"
#endif

__asm__(".section .rodata\n"
	".balign 16\n"
	".globl cc_test_pack\n"
	".hidden cc_test_pack\n"
	"cc_test_pack:\n"
	".incbin \"" CC_TEST_PACK "\"\n"
	".globl cc_test_pack_end\n"
	".hidden cc_test_pack_end\n"
	"cc_test_pack_end:\n"
	".previous\n");
