/*
 * NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * A zone out of the pack the seal writes from the pinned time zone data
 * (tools/nonos_seal/zone_pack.py), in the layout of the tzdata file of
 * Android: a header ("tzdata" and the version in 12 bytes, then the
 * offsets of the index, the data and the end, big-endian), entries of a
 * NUL-padded name of 40 bytes, a start in the data, a length and a word
 * unused, then the compiled zones. Every offset is checked against the
 * header before a byte is copied, and a read past the end of the file is
 * short, so a pack that lies gives EINVAL or EIO, never bytes outside its
 * data. A name not in it, or no pack, gives ENOENT, as a missing zone file
 * does.
 */
#define _GNU_SOURCE
#include <errno.h>
#include <fcntl.h>
#include <string.h>
#include <sys/syscall.h>
#include "nonos.h"
#include "map_whole.h"

enum { HEAD_LEN = 24, NAME_LEN = 40, ENTRY_LEN = 52, BATCH = 64, MAX_ZONES = 4096 };

static const char pack_path[] = "/usr/share/zoneinfo/tzdata";

static uint64_t be32(const unsigned char *p)
{
	return (uint64_t)p[0] << 24 | (uint64_t)p[1] << 16 | (uint64_t)p[2] << 8 | p[3];
}

static long sys(long n, long a, long b, long c, long d)
{
	return __nonos_syscall(n, a, b, c, d, 0, 0);
}

static long find(long fd, const char *name, size_t l, size_t *size)
{
	unsigned char head[HEAD_LEN] = { 0 };
	long n = sys(SYS_pread64, fd, (long)head, HEAD_LEN, 0);
	/* A short header would also fail the index bound, as head is zeroed;
	 * the error of a read that failed is what this keeps. */
	if (n != HEAD_LEN) return n < 0 ? n : -EINVAL;
	if (memcmp(head, "tzdata", 6) || head[11]) return -EINVAL;
	uint64_t index = be32(head + 12), data = be32(head + 16), end = be32(head + 20);
	if (index < HEAD_LEN || end < data) return -EINVAL;
	/* A data offset before the index wraps past the bound of zones. */
	if ((data - index) % ENTRY_LEN || (data - index) / ENTRY_LEN > MAX_ZONES) return -EINVAL;
	unsigned char rows[BATCH * ENTRY_LEN] = { 0 };
	for (uint64_t at = index; at < data;) {
		uint64_t want = data - at < sizeof rows ? data - at : sizeof rows;
		if (sys(SYS_pread64, fd, (long)rows, (long)want, (long)at) != (long)want) return -EIO;
		for (const unsigned char *row = rows; row < rows + want; row += ENTRY_LEN) {
			if (memcmp(row, name, l) || row[l]) continue;
			uint64_t start = be32(row + NAME_LEN), len = be32(row + NAME_LEN + 4);
			if (start > end - data || len > end - data - start) return -EINVAL;
			return __nonos_map_copy(fd, data + start, len, size);
		}
		at += want;
	}
	return -ENOENT;
}

hidden long __nonos_zone_from_pack(const char *name, size_t *size)
{
	size_t l = strnlen(name, NAME_LEN);
	if (!l || l >= NAME_LEN) return -ENOENT;
	long fd = sys(SYS_openat, AT_FDCWD, (long)pack_path, O_RDONLY | O_CLOEXEC, 0);
	if (fd < 0) return fd;
	long r = find(fd, name, l, size);
	sys(SYS_close, fd, 0, 0, 0);
	return r;
}
