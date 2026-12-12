/* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * The pack haskell-test carries (tools/nonos_haskell/pack.py writes it), as
 * read only data between haskell_test_pack and haskell_test_pack_end.
 * HASKELL_TEST_PACK is its path when this file is compiled (build.sh).
 */
#ifndef HASKELL_TEST_PACK
#error "HASKELL_TEST_PACK names the pack file (build.sh)"
#endif

__asm__(".section .rodata\n"
	".balign 16\n"
	".globl haskell_test_pack\n"
	".hidden haskell_test_pack\n"
	"haskell_test_pack:\n"
	".incbin \"" HASKELL_TEST_PACK "\"\n"
	".globl haskell_test_pack_end\n"
	".hidden haskell_test_pack_end\n"
	"haskell_test_pack_end:\n"
	".previous\n");
