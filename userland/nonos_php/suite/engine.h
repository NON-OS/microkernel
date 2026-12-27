/* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * The PHP of php-test (sapi.c, match.c), seen from the runner without the
 * headers of PHP: an engine and one request for each script, its output
 * on the descriptors 1 and 2, as the CLI program writes it.
 */
#ifndef PHP_TEST_ENGINE_H
#define PHP_TEST_ENGINE_H
#include <stddef.h>

/* What every script shares: the program name and the signal state of
 * the engine. */
void php_test_start(const char *argv0);
/* One script: an engine started with the settings run-tests.php gives
 * every test and then INI (those of the test, as `php -d` takes them, one
 * a line, INI_LEN bytes), the script at PATH run in one request, and the
 * engine shut down. 0 once the request ran, -1 when the engine or the
 * request did not start. */
int php_test_script(const char *path, const char *ini, size_t ini_len);
/* 1 when the LEN bytes of TEXT match the pattern RE (RE_LEN bytes) whole,
 * as run-tests.php matches /^RE$/s; 0 when not; -1 with WHY when RE is
 * not a pattern or the match cannot be run. */
int php_test_match(const char *re, size_t re_len, const char *text, size_t len, char *why, size_t n);
#endif
