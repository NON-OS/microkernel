/*
 * NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * Links in the fake vfs, by the rules of capsule_vfs: the gates first (a
 * rooted caller is refused SYMLINK and READLINK EACCES, a tool tree is ENOENT
 * to a caller outside it, /toolchains EROFS to a writer), then the store
 * (store/fdtable/links.rs): only strictly below /tmp outside the tool trees
 * (EPERM), a target of 1 to 255 bytes (EINVAL), over no entry (EEXIST), in
 * a directory (ENOENT, ENOTDIR). Only the process that made a link reads
 * it or is shown it by a STAT; any other is EACCES (server/link_walk.rs).
 */
#include <errno.h>
#include <stdio.h>
#include <string.h>
#include "fake.h"
#include "fake_links.h"

struct link { char path[256], target[256]; uint32_t owner; uint64_t times[3]; };
static struct link links[16]; static int nlinks;
long fake_symlinks, fake_readlinks, fake_nofollow_stats;

void fake_links_reset(void) { nlinks = 0; fake_symlinks = fake_readlinks = fake_nofollow_stats = 0; }

void fake_link_of(const char *path, const char *target, uint32_t owner)
{
	snprintf(links[nlinks].path, 256, "%s", path);
	snprintf(links[nlinks].target, 256, "%s", target);
	links[nlinks].times[0] = links[nlinks].times[1] = links[nlinks].times[2] = 7250;
	links[nlinks++].owner = owner;
}

static struct link *link_at(const char *path)
{
	for (int i = 0; i < nlinks; i++) if (!strcmp(links[i].path, path)) return &links[i];
	return 0;
}

const char *fake_link_nth(int i, int *mine) { return i < nlinks ? *mine = links[i].owner == __nonos_pid, links[i].path : 0; }
char *fake_link_find(const char *p, int *mine) { struct link *l = link_at(p); return l ? *mine = l->owner == __nonos_pid, l->path : 0; }
uint64_t *fake_link_times(const char *p) { struct link *l = link_at(p); return l ? l->times : 0; }

static int below(const char *path, const char *dir)
{
	size_t n = strlen(dir);
	return !strncmp(path, dir, n) && (!path[n] || path[n] == '/');
}

/* STAT of path through vfs: its status, and whether it is a directory. */
static int32_t look(fake_vfs_fn *vfs, uint32_t pid, const char *path, int *dir)
{
	unsigned char pl[260], out[64];
	size_t l = strlen(path), n;
	memcpy(pl, &pid, 4);
	pl[4] = l;
	memcpy(pl + 5, path, l);
	int32_t st = vfs(5, pl, 5 + l, out, &n);
	*dir = !st && (out[8] & 1);
	return st;
}

static int32_t make(fake_vfs_fn *vfs, uint32_t pid, const char *path, const unsigned char *t)
{
	int dir;
	if (below(path, "/tmp/cc") || below(path, "/tmp/rustc") || below(path, "/tmp/go")) return -ENOENT;
	if (below(path, "/toolchains")) return -EROFS;
	if (strncmp(path, "/tmp/", 5) || !path[5]) return -EPERM;
	if (!t[0]) return -EINVAL;
	if (link_at(path) || !look(vfs, pid, path, &dir)) return -EEXIST;
	char parent[256];
	snprintf(parent, sizeof parent, "%.*s", (int)(strrchr(path, '/') - path), path);
	int32_t st = look(vfs, pid, parent, &dir);
	if (st) return st;
	if (!dir) return -ENOTDIR;
	snprintf(parent, sizeof parent, "%.*s", t[0], (const char *)t + 1);
	fake_link_of(path, parent, __nonos_pid);
	return 0;
}

int32_t fake_links_call(const unsigned char *tx, size_t tx_len, unsigned char *body, size_t *blen,
                        fake_vfs_fn *vfs)
{
	uint16_t op, flags;
	uint32_t pid;
	char path[256];
	int dir;
	memcpy(&op, tx + 6, 2), memcpy(&flags, tx + 8, 2);
	memcpy(&pid, tx + 20, 4);
	const unsigned char *a = tx + 24;
	if (op == 6) return fake_list_marks(tx, tx_len, body, blen, vfs);   /* fake_list_marks.c */
	if (op == 1 || op == 27 || (op >= 9 && op <= 11)) return fake_link_moves(tx, tx_len, body, blen, vfs);   /* fake_link_moves.c */
	if (op != 5 && op != 31 && op != 32) return vfs(op, tx + 20, tx_len - 20, body, blen);
	*blen = 0;
	if (pid != (uint32_t)__nonos_trap(MK_GETPID, 0, 0, 0, 0, 0, 0)) return -EACCES;
	memcpy(path, a + 1, a[0]);
	path[a[0]] = 0;
	struct link *l = link_at(path);
	fake_symlinks += op == 31, fake_readlinks += op == 32, fake_nofollow_stats += op == 5 && (flags & 1);
	if (op != 5 && fake_stat_root) return -EACCES;
	if (op == 31) return make(vfs, pid, path, a + 1 + a[0]);
	if (l && l->owner != __nonos_pid) return -EACCES;
	if (op == 32 && l) return memcpy(body, l->target, *blen = strlen(l->target)), 0;
	if (op == 32) return look(vfs, pid, path, &dir) ? -ENOENT : -EINVAL;
	if (!l) return vfs(op, tx + 20, tx_len - 20, body, blen);
	if (flags & 1) {
		/* stat.rs link_body: length, link flag, modified, accessed, born, inode, 0777. */
		uint64_t size = strlen(l->target), ino = 42;
		uint32_t bits = 4, mode = 0777;
		memcpy(body, &size, 8), memcpy(body + 8, &bits, 4);
		memcpy(body + 12, l->times, 24);
		memcpy(body + 36, &ino, 8), memcpy(body + 44, &mode, 4);
		*blen = 48;
		return 0;
	}
	/* A STAT that follows: the path the target names, from the folder of the link. */
	unsigned char pl[600];
	char to[520];
	if (l->target[0] == '/') snprintf(to, sizeof to, "%s", l->target);
	else snprintf(to, sizeof to, "%.*s/%s", (int)(strrchr(path, '/') - path), path, l->target);
	memcpy(pl, &pid, 4);
	pl[4] = strlen(to);
	memcpy(pl + 5, to, pl[4]);
	return vfs(5, pl, 5 + pl[4], body, blen);
}
