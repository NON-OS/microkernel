/* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * The pack perl-test carries (tools/nonos_perl/pack.py writes it), as read
 * only data between perl_test_pack and perl_test_pack_end. PERL_TEST_PACK
 * is its path when this file is compiled (perl-test.mk).
 */
#ifndef PERL_TEST_PACK
#error "PERL_TEST_PACK names the pack file (perl-test.mk)"
#endif

__asm__(".section .rodata\n"
	".balign 16\n"
	".globl perl_test_pack\n"
	".hidden perl_test_pack\n"
	"perl_test_pack:\n"
	".incbin \"" PERL_TEST_PACK "\"\n"
	".globl perl_test_pack_end\n"
	".hidden perl_test_pack_end\n"
	"perl_test_pack_end:\n"
	".previous\n");
