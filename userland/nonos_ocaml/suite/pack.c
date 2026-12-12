/* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * The pack ocaml-test carries (tools/nonos_ocaml/pack.py writes it), as read
 * only data between ocaml_test_pack and ocaml_test_pack_end. OCAML_TEST_PACK
 * is its path when this file is compiled (build.sh).
 */
#ifndef OCAML_TEST_PACK
#error "OCAML_TEST_PACK names the pack file (build.sh)"
#endif

__asm__(".section .rodata\n"
	".balign 16\n"
	".globl ocaml_test_pack\n"
	".hidden ocaml_test_pack\n"
	"ocaml_test_pack:\n"
	".incbin \"" OCAML_TEST_PACK "\"\n"
	".globl ocaml_test_pack_end\n"
	".hidden ocaml_test_pack_end\n"
	"ocaml_test_pack_end:\n"
	".previous\n");
