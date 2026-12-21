/* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * One case: the run of case I of the OCaml program (ocaml_test.ml), its
 * standard input an empty file and its standard output and error both in
 * OUT_FILE, as ocamltest runs a test program, the descriptors 0 to 2 put
 * back after it. The case passes when it ends with 0 and its output is,
 * byte for byte, its reference file (the comparison of ocamltest on a
 * system whose lines end in LF; no reference file is an empty one). An
 * output or reference no memory holds fails the case. Included by runner.c.
 */
#define OUT_FILE "ocaml-test.out"
#define IN_FILE "ocaml-test.in"

enum verdict { V_PASS, V_FAIL };
static int saved_std[3] = { -1, -1, -1 };

static void keep_std(void)
{
	for (int fd = 0; fd < 3; fd++) {
		saved_std[fd] = fcntl(fd, F_DUPFD_CLOEXEC, STDERR_FILENO + 1);
		if (saved_std[fd] < 0) {
			record("ocaml-test: descriptor %d cannot be kept: %s\n", fd, strerror(errno));
			_exit(2);
		}
	}
}

static void put_back_std(void)
{
	for (int fd = 0; fd < 3; fd++)
		if (dup2(saved_std[fd], fd) < 0) {
			record("ocaml-test: descriptor %d cannot be put back: %s\n", fd, strerror(errno));
			_exit(2);
		}
}

/* The whole of PATH in *DATA (malloc), its size in *SIZE; -1 with errno. */
static int read_all(const char *path, char **data, size_t *size)
{
	struct stat st;
	int fd = open(path, O_RDONLY | O_CLOEXEC);
	if (fd < 0) return -1;
	*data = 0;
	errno = 0;
	if (fstat(fd, &st) || !(*data = malloc((size_t)st.st_size + 1))) {
		int e = errno ? errno : ENOMEM;
		close(fd);
		errno = e;
		return -1;
	}
	size_t got = 0;
	while (got < (size_t)st.st_size) {
		ssize_t r = read(fd, *data + got, (size_t)st.st_size - got);
		if (r < 0 && errno == EINTR) continue;
		if (r <= 0) break;
		got += (size_t)r;
	}
	close(fd);
	*size = got;
	if (got == (size_t)st.st_size) return 0;
	free(*data);
	errno = EIO;
	return -1;
}

#include "tail.h"

/* The verdict of output OUT against reference REF, the reason in WHY. */
static enum verdict compare(const char *out, size_t n_out, const char *ref, size_t n_ref,
	char *why, size_t size)
{
	size_t at = 0;
	while (at < n_out && at < n_ref && out[at] == ref[at]) at++;
	if (at == n_out && at == n_ref) return V_PASS;
	snprintf(why, size, "output of %zu bytes, the reference %zu, first different at byte %zu",
		n_out, n_ref, at);
	return V_FAIL;
}

static enum verdict run_case(int i, const char *name, char *why, size_t size)
{
	char ref_path[128], *out = 0, *ref = 0;
	size_t n_out, n_ref;
	int in = open(IN_FILE, O_RDWR | O_CREAT | O_TRUNC | O_CLOEXEC, 0644);
	int fd = open(OUT_FILE, O_RDWR | O_CREAT | O_TRUNC | O_CLOEXEC, 0644);
	if (in < 0 || fd < 0 || dup2(in, 0) < 0 || dup2(fd, 1) < 0 || dup2(fd, 2) < 0) {
		snprintf(why, size, "the case cannot be set up: %s", strerror(errno));
		if (in >= 0) close(in);
		if (fd >= 0) close(fd);
		put_back_std();
		return V_FAIL;
	}
	close(in);
	close(fd);
	int code = ocaml_case(i);
	put_back_std();
	if (code < 0) {
		snprintf(why, size, "the run raised past the runner");
		return V_FAIL;
	}
	if (code > 0) {
		exit_why(code, why, size);
		return V_FAIL;
	}
	if (reference_of(name, ref_path, sizeof ref_path) || read_all(ref_path, &ref, &n_ref)) {
		snprintf(why, size, "the reference cannot be read: %s", strerror(errno));
		return V_FAIL;
	}
	if (read_all(OUT_FILE, &out, &n_out)) {
		snprintf(why, size, "the output cannot be read back: %s", strerror(errno));
		free(ref);
		return V_FAIL;
	}
	enum verdict v = compare(out, n_out, ref, n_ref, why, size);
	free(out);
	free(ref);
	return v;
}
