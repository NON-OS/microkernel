/*
 * NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 *
 * This program is free software: you can redistribute it and/or modify
 * it under the terms of the GNU Affero General Public License as published by
 * the Free Software Foundation, either version 3 of the License, or
 * (at your option) any later version.
 *
 * This program is distributed in the hope that it will be useful,
 * but WITHOUT ANY WARRANTY; without even the implied warranty of
 * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
 * GNU Affero General Public License for more details.
 *
 * You should have received a copy of the GNU Affero General Public License
 * along with this program. If not, see <https://www.gnu.org/licenses/>.
 */
/*
 * The failed assert of a libc++ test, compiled with -D__assert_fail=t_assert_fail:
 * the test fails with status 1 and the runner goes on, where the C library
 * __assert_fail would abort the whole run.
 */
#include <stdio.h>

_Noreturn void t_exit(int);

/* What the print.c defines of libc-test for runner.c: the failure status of a test,
 * which a libc++ test never sets apart from its return value. */
volatile int t_status;

_Noreturn void t_assert_fail(const char *expr, const char *file, unsigned line, const char *func)
{
	printf("  assertion failed: %s:%u: %s: %s\n", file, line, func ? func : "?", expr);
	t_exit(1);
}
