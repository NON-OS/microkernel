/* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * The pack elixir-test carries (tools/nonos_elixir/pack.py writes it), as read
 * only data between elixir_test_pack and elixir_test_pack_end. ELIXIR_TEST_PACK
 * is its path when this file is compiled (elixir-test.mk).
 */
#ifndef ELIXIR_TEST_PACK
#error "ELIXIR_TEST_PACK names the pack file (elixir-test.mk)"
#endif

__asm__(".section .rodata\n"
	".balign 16\n"
	".globl elixir_test_pack\n"
	".hidden elixir_test_pack\n"
	"elixir_test_pack:\n"
	".incbin \"" ELIXIR_TEST_PACK "\"\n"
	".globl elixir_test_pack_end\n"
	".hidden elixir_test_pack_end\n"
	"elixir_test_pack_end:\n"
	".previous\n");
