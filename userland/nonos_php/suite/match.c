/* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * The match of the output of a test against the pattern of its EXPECTF or
 * EXPECTREGEX section, as run-tests.php matches it with preg_match of
 * /^RE$/s: the PCRE2 PHP carries, the pattern between ^ and $, dot
 * matching a newline. The match runs outside any request, so it needs no
 * state of PHP.
 */
#include "php.h"
#include "ext/pcre/php_pcre.h"
#include "engine.h"

int php_test_match(const char *re, size_t re_len, const char *text, size_t len, char *why, size_t n)
{
	char *whole = malloc(re_len + 3);
	if (!whole) {
		snprintf(why, n, "no memory for the pattern");
		return -1;
	}
	whole[0] = '^';
	memcpy(whole + 1, re, re_len);
	memcpy(whole + 1 + re_len, "$", 2);
	int code;
	PCRE2_SIZE at;
	pcre2_code *p = pcre2_compile((PCRE2_SPTR)whole, re_len + 2, PCRE2_DOTALL, &code, &at, NULL);
	free(whole);
	if (!p) {
		PCRE2_UCHAR msg[120];
		pcre2_get_error_message(code, msg, sizeof msg);
		snprintf(why, n, "the pattern does not compile at %zu: %s", (size_t)at, (char *)msg);
		return -1;
	}
	pcre2_match_data *md = pcre2_match_data_create_from_pattern(p, NULL);
	int r = md ? pcre2_match(p, (PCRE2_SPTR)text, len, 0, 0, md, NULL) : PCRE2_ERROR_NOMEMORY;
	if (md) pcre2_match_data_free(md);
	pcre2_code_free(p);
	if (r >= 0) return 1;
	if (r == PCRE2_ERROR_NOMATCH) return 0;
	PCRE2_UCHAR msg[120];
	pcre2_get_error_message(r, msg, sizeof msg);
	snprintf(why, n, "the match did not run: %s", (char *)msg);
	return -1;
}
