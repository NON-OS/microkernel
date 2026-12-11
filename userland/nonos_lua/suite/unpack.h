/* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * The carried suite written out as files, since the suite reads itself by
 * name (loadfile, require, io.open): every file under the work directory,
 * which becomes the current one. A file already there with the carried
 * bytes is left alone, so a resume does not write the suite again.
 * Included by runner.c.
 */
static int same_bytes(const char *path, const struct suite_file *f)
{
	struct stat st;
	if (stat(path, &st) || (unsigned long)st.st_size != f->size) return 0;
	int fd = open(path, O_RDONLY);
	if (fd < 0) return 0;
	unsigned long at = 0;
	char b[4096];
	ssize_t r;
	while (at < f->size && (r = read(fd, b, sizeof b)) > 0) {
		if ((unsigned long)r > f->size - at || memcmp(b, f->data + at, (size_t)r)) break;
		at += (unsigned long)r;
	}
	close(fd);
	return at == f->size;
}

static int write_file(const char *path, const struct suite_file *f)
{
	int fd = open(path, O_WRONLY | O_CREAT | O_TRUNC, 0644);
	if (fd < 0) return -1;
	unsigned long at = 0;
	while (at < f->size) {
		ssize_t w = write(fd, f->data + at, f->size - at);
		if (w < 0 && errno == EINTR) continue;
		if (w <= 0) {
			close(fd);
			return -1;
		}
		at += (unsigned long)w;
	}
	return close(fd);
}

/* 0 with the suite in `dir` and `dir` the current directory. */
static int unpack_suite(const char *dir)
{
	if (mkdir(dir, 0755) && errno != EEXIST) return -1;
	if (chdir(dir)) return -1;
	for (const struct suite_file *f = suite_files; f->name; f++)
		if (!same_bytes(f->name, f) && write_file(f->name, f)) return -1;
	return 0;
}
