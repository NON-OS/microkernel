/* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * The pack of r-test: R_HOME and the test files are too large to be
 * carried inside the program (the kernel loads no program image over
 * 16 MiB), so they are one file of the store, R_TEST_PACK (default
 * /usr/lib/r-test.pack), read whole and written out under the work
 * directory by unpack.h, which leaves a file already there with the
 * carried bytes alone. Included by runner.c after unpack.h.
 */
#ifndef R_TEST_PACK
#define R_TEST_PACK "/usr/lib/r-test.pack"
#endif

/* The whole pack in memory, or NULL with errno set. */
static unsigned char *read_pack(const char *path, unsigned long *len)
{
	struct stat st;
	int fd = open(path, O_RDONLY | O_CLOEXEC);
	if (fd < 0) return NULL;
	if (fstat(fd, &st) || st.st_size <= 0) {
		close(fd);
		errno = errno ? errno : EINVAL;
		return NULL;
	}
	unsigned char *data = malloc((size_t)st.st_size);
	unsigned long at = 0, size = (unsigned long)st.st_size;
	while (data && at < size) {
		ssize_t r = read(fd, data + at, size - at);
		if (r < 0 && errno == EINTR) continue;
		if (r <= 0) {
			free(data);
			data = NULL;
			errno = r == 0 ? EIO : errno;
			break;
		}
		at += (unsigned long)r;
	}
	close(fd);
	*len = size;
	return data;
}

/* 0 with the pack written out under work and work the current directory. */
static int place_pack(const char *work_dir)
{
	const char *path = getenv("R_TEST_PACK");
	unsigned long len = 0;
	if (!path || !path[0]) path = R_TEST_PACK;
	unsigned char *pack = read_pack(path, &len);
	if (!pack) return -1;
	int placed = unpack_suite(work_dir, pack, len);
	int saved = errno;
	free(pack);
	errno = saved;
	return placed;
}
