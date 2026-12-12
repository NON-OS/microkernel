/* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * The pack erlang-test carries (tools/nonos_erlang/pack.py writes it), as read
 * only data between erlang_test_pack and erlang_test_pack_end. ERLANG_TEST_PACK
 * is its path when this file is compiled (erlang-test.mk).
 */
#ifndef ERLANG_TEST_PACK
#error "ERLANG_TEST_PACK names the pack file (erlang-test.mk)"
#endif

__asm__(".section .rodata\n"
	".balign 16\n"
	".globl erlang_test_pack\n"
	".hidden erlang_test_pack\n"
	"erlang_test_pack:\n"
	".incbin \"" ERLANG_TEST_PACK "\"\n"
	".globl erlang_test_pack_end\n"
	".hidden erlang_test_pack_end\n"
	"erlang_test_pack_end:\n"
	".previous\n");
