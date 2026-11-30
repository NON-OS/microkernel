/*
 * NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * Advisory locks: fcntl's record locks (F_SETLK, F_SETLKW, F_GETLK), their
 * open-description form (F_OFD_*), and flock.
 *
 * The store keeps no locks, and no service holds them for a set of
 * processes, so this table is the process's own. Within a process it is
 * exact, as POSIX defines the locks:
 *
 *   - a record lock belongs to the process, so two of its own never
 *     conflict (a lock over one it holds replaces that part), and every
 *     one it holds on a file goes when it closes any descriptor of that
 *     file;
 *   - an open-description lock belongs to the description, so two
 *     descriptions in one process conflict with each other and with the
 *     process's record locks, and go when the description's last
 *     descriptor closes;
 *   - flock's whole-file locks belong to the description too, and are a
 *     table of their own (on Linux they never meet fcntl's).
 *
 * What another process holds is not seen: two programs writing one file
 * must agree some other way (README). SQLite in one process, which
 * coordinates its own connections over the record locks, works as on Linux.
 *
 * A file is named by its path, which fd.c keeps current across rename and
 * unlink (__nonos_locks_rename).
 */
#define _GNU_SOURCE
#include <errno.h>
#include <fcntl.h>
#include <limits.h>
#include <pthread.h>
#include <stdint.h>
#include <stdlib.h>
#include <string.h>
#include <sys/file.h>
#include "nonos.h"
#include "fd.h"

/* The owner of the process's record locks: one for all its descriptors. */
#define PROCESS_OWNER ((const void *)&locks)

struct lock {
	struct lock *next;
	const void *owner;       /* PROCESS_OWNER, or the description */
	int whole;               /* flock's table, not fcntl's */
	short type;              /* F_RDLCK or F_WRLCK */
	int64_t start, end;      /* bytes start..end, end INT64_MAX: to the end and beyond */
	char path[NONOS_PATH_MAX + 1];
};

static pthread_mutex_t m = PTHREAD_MUTEX_INITIALIZER;
static pthread_cond_t freed = PTHREAD_COND_INITIALIZER;
static struct lock *locks;
/* Set once a lock is first taken: until then a close has nothing to drop,
 * and does not take the table's mutex to find that out. */
static int any;

hidden void __nonos_ofd_path(struct nonos_ofd *o, char out[NONOS_PATH_MAX + 1]);
hidden long __nonos_ofd_tell(struct nonos_ofd *o);
hidden long __nonos_ofd_size(struct nonos_ofd *o);

/* The first lock on path that a lock of `type` over start..end by owner
 * would conflict with, in flock's table or fcntl's; 0 for none. */
static struct lock *conflict(const char *path, int whole, const void *owner, int type,
                             int64_t start, int64_t end)
{
	for (struct lock *l = locks; l; l = l->next)
		if (l->whole == whole && l->owner != owner && strcmp(l->path, path) == 0
		    && l->start <= end && start <= l->end
		    && (l->type == F_WRLCK || type == F_WRLCK))
			return l;
	return 0;
}

/* Take owner's locks on path off start..end, keeping what lies outside it
 * (a lock split in two needs a new entry: -ENOLCK when there is no memory
 * for one, and then nothing has changed). */
static int clear(const char *path, int whole, const void *owner, int64_t start, int64_t end)
{
	/* Count the splits first, so a failure leaves the table as it was. */
	struct lock *spare = 0;
	for (struct lock *l = locks; l; l = l->next)
		if (l->whole == whole && l->owner == owner && !strcmp(l->path, path)
		    && l->start < start && l->end > end) {
			struct lock *n = malloc(sizeof *n);
			if (!n) {
				while (spare) { struct lock *x = spare->next; free(spare); spare = x; }
				return -ENOLCK;
			}
			n->next = spare;
			spare = n;
		}
	for (struct lock **p = &locks; *p;) {
		struct lock *l = *p;
		if (l->whole != whole || l->owner != owner || strcmp(l->path, path)
		    || l->end < start || l->start > end) {
			p = &l->next;
			continue;
		}
		if (l->start < start && l->end > end) {
			struct lock *n = spare;
			spare = n->next;
			*n = *l;
			n->start = end + 1;
			l->end = start - 1;
			n->next = l->next;
			l->next = n;
			p = &n->next;
		} else if (l->start < start) {
			l->end = start - 1;
			p = &l->next;
		} else if (l->end > end) {
			l->start = end + 1;
			p = &l->next;
		} else {
			*p = l->next;
			free(l);
		}
	}
	return 0;
}

static int add(const char *path, int whole, const void *owner, int type, int64_t start, int64_t end)
{
	struct lock *n = malloc(sizeof *n);
	if (!n) return -ENOLCK;
	int rc = clear(path, whole, owner, start, end);
	if (rc) { free(n); return rc; }
	/* An owner's locks of one type that touch become one, as Linux keeps
	 * them, so F_GETLK reports the whole range. */
	for (struct lock **p = &locks; *p;) {
		struct lock *l = *p;
		if (l->whole == whole && l->owner == owner && l->type == type && !strcmp(l->path, path)
		    && (l->end == INT64_MAX || l->end + 1 >= start)
		    && (end == INT64_MAX || end + 1 >= l->start)) {
			if (l->start < start) start = l->start;
			if (l->end > end) end = l->end;
			*p = l->next;
			free(l);
		} else {
			p = &l->next;
		}
	}
	n->owner = owner;
	n->whole = whole;
	n->type = type;
	n->start = start;
	n->end = end;
	strcpy(n->path, path);
	n->next = locks;
	locks = n;
	__atomic_store_n(&any, 1, __ATOMIC_RELEASE);
	return 0;
}

/* The bytes a struct flock names, from its whence, start and length. */
static int range(struct nonos_ofd *o, const struct flock *fl, int64_t *start, int64_t *end)
{
	int64_t base;
	switch (fl->l_whence) {
	case SEEK_SET: base = 0; break;
	case SEEK_CUR: base = __nonos_ofd_tell(o); break;
	case SEEK_END: base = __nonos_ofd_size(o); break;
	default: return -EINVAL;
	}
	if (base < 0) return base;
	if ((fl->l_start > 0 && base > INT64_MAX - fl->l_start)) return -EOVERFLOW;
	int64_t s = base + fl->l_start, e;
	if (fl->l_len > 0) {
		if (s > INT64_MAX - (fl->l_len - 1)) return -EOVERFLOW;
		e = s + fl->l_len - 1;
	} else if (fl->l_len < 0) {
		/* l_len negative: the bytes before start. */
		e = s - 1;
		if (fl->l_len == INT64_MIN || s + fl->l_len < 0) return -EINVAL;
		s += fl->l_len;
	} else {
		e = INT64_MAX;
	}
	if (s < 0) return -EINVAL;
	*start = s;
	*end = e;
	return 0;
}

/* fcntl's F_GETLK, F_SETLK, F_SETLKW and their F_OFD_ forms on o. */
hidden long __nonos_lock_fcntl(struct nonos_ofd *o, int cmd, struct flock *fl)
{
	int ofd = cmd == F_OFD_GETLK || cmd == F_OFD_SETLK || cmd == F_OFD_SETLKW;
	int get = cmd == F_GETLK || cmd == F_OFD_GETLK;
	int wait = cmd == F_SETLKW || cmd == F_OFD_SETLKW;
	if (o->kind != K_FILE) return -EINVAL;
	if (fl->l_type != F_RDLCK && fl->l_type != F_WRLCK && fl->l_type != F_UNLCK) return -EINVAL;
	if (ofd && fl->l_pid != 0) return -EINVAL;
	if (!get) {
		/* A read lock needs a descriptor open for reading, a write lock
		 * one open for writing. */
		int acc = ofd_flags(o) & O_ACCMODE;
		if (fl->l_type == F_RDLCK && acc == O_WRONLY) return -EBADF;
		if (fl->l_type == F_WRLCK && acc == O_RDONLY) return -EBADF;
	}
	int64_t start, end;
	int rc = range(o, fl, &start, &end);
	if (rc) return rc;
	char path[NONOS_PATH_MAX + 1];
	__nonos_ofd_path(o, path);
	const void *owner = ofd ? (const void *)o : PROCESS_OWNER;

	pthread_mutex_lock(&m);
	if (get) {
		if (fl->l_type == F_UNLCK) { rc = -EINVAL; goto out; }
		struct lock *l = conflict(path, 0, owner, fl->l_type, start, end);
		if (!l) {
			fl->l_type = F_UNLCK;
		} else {
			fl->l_type = l->type;
			fl->l_whence = SEEK_SET;
			fl->l_start = l->start;
			fl->l_len = l->end == INT64_MAX ? 0 : l->end - l->start + 1;
			fl->l_pid = l->owner == PROCESS_OWNER ? (pid_t)__nonos_pid : -1;
		}
		goto out;
	}
	if (fl->l_type == F_UNLCK) {
		rc = clear(path, 0, owner, start, end);
		pthread_cond_broadcast(&freed);
		goto out;
	}
	while (conflict(path, 0, owner, fl->l_type, start, end)) {
		if (!wait) { rc = -EAGAIN; goto out; }
		__nonos_cond_wait(&freed, &m, 0);
		/* The description's path may have changed while it waited. */
		__nonos_ofd_path(o, path);
	}
	rc = add(path, 0, owner, fl->l_type, start, end);
	/* A write lock turned read, or part of one given up, may let a waiter
	 * in. */
	pthread_cond_broadcast(&freed);
out:
	pthread_mutex_unlock(&m);
	return rc;
}

/* flock(2) on o: LOCK_SH, LOCK_EX or LOCK_UN, with LOCK_NB not to wait. */
hidden long __nonos_lock_flock(struct nonos_ofd *o, int op)
{
	int nb = op & LOCK_NB, what = op & ~LOCK_NB;
	if (what != LOCK_SH && what != LOCK_EX && what != LOCK_UN) return -EINVAL;
	if (o->kind != K_FILE && o->kind != K_DIR) return -EINVAL;
	char path[NONOS_PATH_MAX + 1];
	__nonos_ofd_path(o, path);
	int type = what == LOCK_EX ? F_WRLCK : F_RDLCK;
	long rc = 0;
	pthread_mutex_lock(&m);
	if (what == LOCK_UN) {
		rc = clear(path, 1, o, 0, INT64_MAX);
		pthread_cond_broadcast(&freed);
		goto out;
	}
	/* Converting a lock is not atomic on Linux either: the old one goes
	 * first, and a waiter may get in between. */
	if ((rc = clear(path, 1, o, 0, INT64_MAX))) goto out;
	pthread_cond_broadcast(&freed);
	while (conflict(path, 1, o, type, 0, INT64_MAX)) {
		if (nb) { rc = -EWOULDBLOCK; goto out; }
		__nonos_cond_wait(&freed, &m, 0);
		__nonos_ofd_path(o, path);
	}
	rc = add(path, 1, o, type, 0, INT64_MAX);
out:
	pthread_mutex_unlock(&m);
	return rc;
}

/* A descriptor of o is being closed: the process's record locks on its
 * file go, as POSIX has it, whichever descriptor took them. */
hidden void __nonos_locks_fd_closed(struct nonos_ofd *o)
{
	if (o->kind != K_FILE || !__atomic_load_n(&any, __ATOMIC_ACQUIRE)) return;
	char path[NONOS_PATH_MAX + 1];
	__nonos_ofd_path(o, path);
	pthread_mutex_lock(&m);
	/* Nothing is split over the whole range, so this cannot fail. */
	clear(path, 0, PROCESS_OWNER, 0, INT64_MAX);
	pthread_cond_broadcast(&freed);
	pthread_mutex_unlock(&m);
}

/* o's last descriptor has closed: its own locks, fcntl's and flock's, go. */
hidden void __nonos_locks_released(struct nonos_ofd *o)
{
	if (!__atomic_load_n(&any, __ATOMIC_ACQUIRE)) return;
	pthread_mutex_lock(&m);
	for (struct lock **p = &locks; *p;) {
		struct lock *l = *p;
		if (l->owner == o) { *p = l->next; free(l); }
		else p = &l->next;
	}
	pthread_cond_broadcast(&freed);
	pthread_mutex_unlock(&m);
}

/* A rename (or an unlink that moved an open file aside) took `from` to
 * `to`: the locks on it, or on what was under it, follow. */
hidden void __nonos_locks_rename(const char *from, const char *to)
{
	size_t fl = strlen(from), tl = strlen(to);
	pthread_mutex_lock(&m);
	for (struct lock *l = locks; l; l = l->next) {
		if (!strcmp(l->path, from)) {
			strcpy(l->path, to);
		} else if (!strncmp(l->path, from, fl) && l->path[fl] == '/'
		           && tl + strlen(l->path + fl) <= NONOS_PATH_MAX) {
			memmove(l->path + tl, l->path + fl, strlen(l->path + fl) + 1);
			memcpy(l->path, to, tl);
		}
	}
	pthread_mutex_unlock(&m);
}
