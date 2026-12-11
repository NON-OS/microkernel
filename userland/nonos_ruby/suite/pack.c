/* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * The pack ruby-test carries (tools/nonos_ruby/pack.py writes it), as read
 * only data between ruby_test_pack and ruby_test_pack_end. RUBY_TEST_PACK
 * is its path when this file is compiled (ruby-test.mk).
 */
#ifndef RUBY_TEST_PACK
#error "RUBY_TEST_PACK names the pack file (ruby-test.mk)"
#endif

__asm__(".section .rodata\n"
	".balign 16\n"
	".globl ruby_test_pack\n"
	".hidden ruby_test_pack\n"
	"ruby_test_pack:\n"
	".incbin \"" RUBY_TEST_PACK "\"\n"
	".globl ruby_test_pack_end\n"
	".hidden ruby_test_pack_end\n"
	"ruby_test_pack_end:\n"
	".previous\n");
