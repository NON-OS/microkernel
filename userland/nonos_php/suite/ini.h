/* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * One script of php-test, as `php -d SETTING... -f SCRIPT` runs it: the
 * engine started with the settings of run-tests.php and then those of the
 * test as the INI entries of the SAPI (read by php_init_config, as -d
 * gives them), one request set up as the CLI program sets it up (the
 * script opened as a file before it, the first line skipped when it starts
 * with #!, STDIN, STDOUT and STDERR, headers neither sent nor refused),
 * and the engine shut down again, so nothing of one script stays for the
 * next. Included by sapi.c.
 */
int php_test_script(const char *path, const char *ini, size_t ini_len)
{
	char *argv[2] = { (char *)path, NULL };
	size_t base = sizeof test_ini - 1;
	char *entries = malloc(base + ini_len + 1);
	if (!entries) return -1;
	memcpy(entries, test_ini, base);
	memcpy(entries + base, ini, ini_len);
	entries[base + ini_len] = 0;
	sapi_startup(&test_sapi);
	test_sapi.php_ini_ignore = 1;
	test_sapi.phpinfo_as_text = 1;
	test_sapi.ini_entries = entries;
	test_sapi.executable_location = (char *)location;
	int r = -1;
	FILE *fp = NULL;
	if (test_sapi.startup(&test_sapi) == SUCCESS && (fp = fopen(path, "rb"))) {
		zend_file_handle script;
		zend_stream_init_fp(&script, fp, path);
		script.primary_script = 1;
		SG(options) |= SAPI_OPTION_NO_CHDIR;
		SG(request_info).argc = 1;
		SG(request_info).argv = argv;
		SG(request_info).path_translated = (char *)path;
		if (php_request_startup() == SUCCESS) {
			CG(skip_shebang) = 1;
			zend_is_auto_global(ZSTR_KNOWN(ZEND_STR_AUTOGLOBAL_SERVER));
			PG(during_request_startup) = 0;
			register_handles();
			php_execute_script(&script);
			r = 0;
		}
		zend_destroy_file_handle(&script);
		if (!r) php_request_shutdown(NULL);
		SG(request_info).argv = NULL;
		SG(request_info).path_translated = NULL;
	}
	if (php_get_module_initialized()) php_module_shutdown();
	sapi_shutdown();
	test_sapi.ini_entries = NULL;
	free(entries);
	return r;
}
