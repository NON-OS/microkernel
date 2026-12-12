/* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * The pack php-test carries (tools/nonos_php/pack.py writes it), as read
 * only data between php_test_pack and php_test_pack_end. PHP_TEST_PACK
 * is its path when this file is compiled (php-test.mk).
 */
#ifndef PHP_TEST_PACK
#error "PHP_TEST_PACK names the pack file (php-test.mk)"
#endif

__asm__(".section .rodata\n"
	".balign 16\n"
	".globl php_test_pack\n"
	".hidden php_test_pack\n"
	"php_test_pack:\n"
	".incbin \"" PHP_TEST_PACK "\"\n"
	".globl php_test_pack_end\n"
	".hidden php_test_pack_end\n"
	"php_test_pack_end:\n"
	".previous\n");
