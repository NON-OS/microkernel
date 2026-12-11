/* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 */

/* The build moves each ELF initializer array out of process startup.
 * Enter it only when the runner selects that case and handles its failures.
 * Cases without such a section have zero for both weak linker symbols.
 */
typedef void (*t_initializer)(void);

#define T_ENTRY(id) \
	extern t_initializer __start_##id##_init[] __attribute__((weak)); \
	extern t_initializer __stop_##id##_init[] __attribute__((weak)); \
	extern int id##_main(int, char **); \
	static int id(int argc, char **argv) \
	{ \
		for (t_initializer *entry = __start_##id##_init; \
		     entry != __stop_##id##_init; ++entry) (*entry)(); \
		return id##_main(argc, argv); \
	}
