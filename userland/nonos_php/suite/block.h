/* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * NAME.case, as tools/nonos_php/carry.py writes it: sections, each a line
 * `KEY SIZE`, SIZE bytes and a newline. The keys are INI, SKIPIF, FILE,
 * CLEAN, EXPECT and RE, each at most once; FILE and one of EXPECT and RE
 * are always there. Anything else refuses the case. Included by runner.c.
 */
enum { B_INI, B_SKIPIF, B_FILE, B_CLEAN, B_EXPECT, B_RE, B_N };
static const char *const block_keys[B_N] = { "INI", "SKIPIF", "FILE", "CLEAN", "EXPECT", "RE" };

struct block {
	const char *at;
	size_t len;
	int has;
};

static char *case_text;

/* 0 with the sections of NAME.case in B, read into case_text. */
static int read_case(const char *name, struct block *b)
{
	char path[128];
	snprintf(path, sizeof path, "%s.case", name);
	FILE *f = fopen(path, "rb");
	long size = -1;
	if (!f || fseek(f, 0, SEEK_END) || (size = ftell(f)) < 0 || fseek(f, 0, SEEK_SET)) {
		if (f) fclose(f);
		return -1;
	}
	free(case_text);
	case_text = malloc((size_t)size + 1);
	size_t got = case_text ? fread(case_text, 1, (size_t)size, f) : 0;
	if (fclose(f) || !case_text || got != (size_t)size) return -1;
	case_text[size] = 0;
	memset(b, 0, sizeof *b * B_N);
	for (size_t at = 0; at < (size_t)size;) {
		char key[8];
		unsigned long len;
		int used;
		if (sscanf(case_text + at, "%7[A-Z] %lu%n", key, &len, &used) != 2 || case_text[at + used] != '\n') return -1;
		at += (size_t)used + 1;
		int k = 0;
		while (k < B_N && strcmp(key, block_keys[k])) k++;
		if (k == B_N || b[k].has || len > (size_t)size - at || len + at >= (size_t)size || case_text[at + len] != '\n')
			return -1;
		b[k] = (struct block){ case_text + at, len, 1 };
		at += len + 1;
	}
	return b[B_FILE].has && b[B_EXPECT].has + b[B_RE].has == 1 ? 0 : -1;
}

/* 0 once PATH holds the bytes of B alone. */
static int write_script(const char *path, const struct block *b)
{
	int fd = open(path, O_WRONLY | O_CREAT | O_TRUNC | O_CLOEXEC, 0644);
	if (fd < 0) return -1;
	for (size_t at = 0; at < b->len;) {
		ssize_t w = write(fd, b->at + at, b->len - at);
		if (w < 0 && errno == EINTR) continue;
		if (w <= 0) {
			close(fd);
			return -1;
		}
		at += (size_t)w;
	}
	return close(fd);
}
