/* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * What a perl of one case changes for the whole process and a perl of its
 * own process would take with it: the environment (%ENV is the environ of
 * the C library) and the file mode mask. Both are kept when the runner
 * starts and put back after each case, so each case starts from the same
 * ones, as a perl started on its own would. Included by runner.c.
 */
extern char **environ;

static char **kept_env;
static mode_t kept_mask;

static int keep_env(void)
{
	size_t n = 0;
	while (environ && environ[n]) n++;
	kept_env = calloc(n + 1, sizeof *kept_env);
	for (size_t i = 0; kept_env && i < n; i++)
		if (!(kept_env[i] = strdup(environ[i]))) return -1;
	kept_mask = umask(022);
	umask(kept_mask);
	return kept_env ? 0 : -1;
}

/* 0 with the kept environment and mask in force again. */
static int put_back_env(void)
{
	umask(kept_mask);
	if (clearenv()) return -1;
	for (char **e = kept_env; *e; e++) {
		char *eq = strchr(*e, '=');
		if (!eq) continue;
		*eq = 0;
		int r = setenv(*e, eq + 1, 1);
		*eq = '=';
		if (r) return -1;
	}
	return 0;
}
