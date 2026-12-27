/* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * The SAPI of php-test: the embed SAPI of PHP (sapi/embed/php_embed.c)
 * with its output and log written as the CLI program writes them, the
 * settings run-tests.php gives each test, no php.ini read, and an engine
 * of its own for each script (ini.h), as `php -d ... -f SCRIPT` runs it.
 * It is named cli, as the program run-tests.php runs, since tests and PHP
 * itself look at that name.
 */
#include "php.h"
#include "php_main.h"
#include "php_variables.h"
#include "SAPI.h"
#include "engine.h"
#include "handles.h"

/* The -d settings of run-tests.php (ini_overwrites, those of extensions
 * the build has) over the ini defaults of the CLI program. */
static const char test_ini[] =
	"html_errors=0\nregister_argc_argv=1\nimplicit_flush=1\noutput_buffering=0\n"
	"max_execution_time=0\nmax_input_time=-1\ndisplay_errors=1\n"
	"output_handler=\nopen_basedir=\ndisable_functions=\nerror_reporting=E_ALL\n"
	"display_startup_errors=1\nlog_errors=0\nreport_memleaks=1\nreport_zend_debug=0\n"
	"docref_root=\ndocref_ext=\".html\"\nerror_prepend_string=\nerror_append_string=\n"
	"auto_prepend_file=\nauto_append_file=\nignore_repeated_errors=0\nprecision=14\n"
	"serialize_precision=\"-1\"\nmemory_limit=128M\nzend.assertions=1\n"
	"zend.exception_ignore_args=0\nzend.exception_string_param_max_len=15\n"
	"short_open_tag=0\ndate.timezone=UTC\n";

/* What PHP prints goes to the descriptor 1 as the CLI program writes it,
 * and what it logs to the standard error; case.h reads both back. */
static size_t test_write(const char *s, size_t n)
{
	size_t left = n;
	while (left) {
		ssize_t w = write(STDOUT_FILENO, s, left);
		if (w < 0 && errno == EINTR) continue;
		if (w <= 0) {
			php_handle_aborted_connection();
			return n - left;
		}
		s += w;
		left -= (size_t)w;
	}
	return n;
}

static void test_flush(void *ctx)
{
	(void)ctx;
	fflush(stdout);
}
/* No header is written, and none is held back: those of the CLI program. */
static int test_header_op(sapi_header_struct *h, sapi_header_op_enum op, sapi_headers_struct *s)
{
	(void)h;
	(void)op;
	(void)s;
	return 0;
}

static int test_send_headers(sapi_headers_struct *s)
{
	(void)s;
	return SAPI_HEADER_SENT_SUCCESSFULLY;
}

static void test_header(sapi_header_struct *h, void *ctx) { (void)h; (void)ctx; }
static char *test_cookies(void) { return NULL; }

static void test_log(const char *message, int type)
{
	(void)type;
	fprintf(stderr, "%s\n", message);
}

/* The server variables of the CLI program: the environment, then the
 * script, by each name it is known under. */
static void test_variables(zval *vars)
{
	const char *path = SG(request_info).path_translated;
	php_import_environment_variables(vars);
	php_register_variable("PHP_SELF", path, vars);
	php_register_variable("SCRIPT_NAME", path, vars);
	php_register_variable("SCRIPT_FILENAME", path, vars);
	php_register_variable("PATH_TRANSLATED", path, vars);
	php_register_variable("DOCUMENT_ROOT", "", vars);
}

static int test_startup(sapi_module_struct *m) { return php_module_startup(m, NULL); }

static sapi_module_struct test_sapi = {
	"cli", "php-test", test_startup, php_module_shutdown_wrapper, NULL, NULL,
	test_write, test_flush, NULL, NULL, php_error, test_header_op, test_send_headers, test_header, NULL,
	test_cookies, test_variables, test_log, NULL, NULL, STANDARD_SAPI_MODULE_PROPERTIES
};

static const char *location;

void php_test_start(const char *argv0)
{
	location = argv0;
	zend_signal_startup();
}

#include "ini.h"
