/* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * The carried files written out under the work directory, which becomes
 * the current one, since Ruby reads its library and the tests by name. The
 * pack is the one tools/nonos_ruby/pack.py writes: MAGIC, then for each
 * file a 4-byte little-endian name length, the name, a 4-byte size and the
 * bytes, and a name length of 0 at the end. A pack that runs past its end,
 * or a name that is absolute or holds an empty, "." or ".." part, refuses
 * the whole pack. A file already there with the carried bytes is left
 * alone, so a resume does not write it again. A runner that defines
 * UNPACK_HELD(name, bytes, size) keeps the files it answers 1 for in memory,
 * only their directory made (-1, errno set, stops the unpack), so a pack of
 * more files than the vfs lets one client name still unpacks
 * (nonos_php/suite/held.h). Included by runner.c.
 */
#define PACK_MAGIC "NRTPACK1"

static unsigned long le32(const unsigned char *p)
{
	return p[0] | (unsigned long)p[1] << 8 | (unsigned long)p[2] << 16 | (unsigned long)p[3] << 24;
}

static int safe_name(const char *name)
{
	if (!name[0] || name[0] == '/') return 0;
	for (const char *p = name; *p;) {
		size_t n = strcspn(p, "/");
		if (n == 0 || (n == 1 && p[0] == '.') || (n == 2 && p[0] == '.' && p[1] == '.')) return 0;
		p += n + (p[n] == '/');
		if (p[-1] == '/' && !*p) return 0;
	}
	return 1;
}

static int same_bytes(const char *path, const unsigned char *data, unsigned long size)
{
	struct stat st;
	if (stat(path, &st) || (unsigned long)st.st_size != size) return 0;
	int fd = open(path, O_RDONLY);
	if (fd < 0) return 0;
	unsigned long at = 0;
	char b[4096];
	ssize_t r;
	while (at < size && (r = read(fd, b, sizeof b)) > 0) {
		if ((unsigned long)r > size - at || memcmp(b, data + at, (size_t)r)) break;
		at += (unsigned long)r;
	}
	close(fd);
	return at == size;
}

/* Every directory on the way to `path`, made where it is not there. */
static int make_parents(char *path)
{
	for (char *p = strchr(path, '/'); p; p = strchr(p + 1, '/')) {
		*p = 0;
		int r = mkdir(path, 0755);
		*p = '/';
		if (r && errno != EEXIST) return -1;
	}
	return 0;
}

static int write_file(char *path, const unsigned char *data, unsigned long size)
{
	if (same_bytes(path, data, size)) return 0;
	if (make_parents(path)) return -1;
	int fd = open(path, O_WRONLY | O_CREAT | O_TRUNC, 0644);
	if (fd < 0) return -1;
	unsigned long at = 0;
	while (at < size) {
		ssize_t w = write(fd, data + at, size - at);
		if (w < 0 && errno == EINTR) continue;
		if (w <= 0) {
			close(fd);
			return -1;
		}
		at += (unsigned long)w;
	}
	return close(fd);
}

/* 0 with every file of the pack under `dir` and `dir` the current
 * directory; -1 with errno set, EINVAL for a pack that does not read. */
static int unpack_suite(const char *dir, const unsigned char *pack, unsigned long len)
{
	unsigned long at = sizeof PACK_MAGIC - 1;
	if (len < at || memcmp(pack, PACK_MAGIC, at)) goto broken;
	if (mkdir(dir, 0755) && errno != EEXIST) return -1;
	if (chdir(dir)) return -1;
	for (;;) {
		char name[256];
		if (len - at < 4) goto broken;
		unsigned long n = le32(pack + at);
		at += 4;
		if (n == 0) return at == len ? 0 : (errno = EINVAL, -1);
		if (n >= sizeof name || len - at < n + 4) goto broken;
		memcpy(name, pack + at, n);
		name[n] = 0;
		unsigned long size = le32(pack + at + n);
		at += n + 4;
		if (strlen(name) != n || !safe_name(name) || len - at < size) goto broken;
#ifdef UNPACK_HELD
		int kept_in = UNPACK_HELD(name, pack + at, size);
		if (kept_in < 0 || (kept_in && make_parents(name))) return -1;
		if (!kept_in && write_file(name, pack + at, size)) return -1;
#else
		if (write_file(name, pack + at, size)) return -1;
#endif
		at += size;
	}
broken:
	errno = EINVAL;
	return -1;
}
