/* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * The constants STDIN, STDOUT and STDERR of the CLI program
 * (cli_register_file_handles of sapi/cli/php_cli.c): the streams of the
 * descriptors 0, 1 and 2. The first script of the process gets the stdio
 * streams of the C library themselves (php_fopen_wrapper.c does so for
 * the cli SAPI), which its request must not close, as there; every later
 * one gets duplicates of the descriptors, which its request closes, or
 * each script would keep three descriptors open to the end. A stream
 * that does not open leaves all three undefined, as there. Included by
 * sapi.c.
 */
static void register_handles(void)
{
	static int later;
	static const char *const urls[3] = { "php://stdin", "php://stdout", "php://stderr" };
	static const char *const modes[3] = { "rb", "wb", "wb" };
	static const char *const names[3] = { "STDIN", "STDOUT", "STDERR" };
	php_stream *s[3];
	for (int i = 0; i < 3; i++) {
		s[i] = php_stream_open_wrapper_ex(urls[i], modes[i], 0, NULL, NULL);
		if (s[i] && !later) s[i]->flags |= PHP_STREAM_FLAG_NO_RSCR_DTOR_CLOSE;
	}
	later = 1;
	if (!s[0] || !s[1] || !s[2]) {
		for (int i = 0; i < 3; i++)
			if (s[i]) php_stream_close(s[i]);
		return;
	}
	for (int i = 0; i < 3; i++) {
		zend_constant c;
		php_stream_to_zval(s[i], &c.value);
		Z_CONSTANT_FLAGS(c.value) = 0;
		c.name = zend_string_init_interned(names[i], strlen(names[i]), 0);
		zend_register_constant(&c);
	}
}
