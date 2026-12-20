/*
 * Descriptors, paths, files, directories and the console, over vfs_pool
 * (abi/services.toml [vfs]) and the stdin/stdout calls (MSRD, MSOW).
 *
 * Operations outside the store model are refused: links and owner
 * changes, and modes that cannot be represented. Advisory locks belong
 * to the process (locks.c). O_EXCL checks STAT before creation; another
 * process may create the same name between the two calls.
 */
#define _GNU_SOURCE
#include <errno.h>
#include <fcntl.h>
#include <limits.h>
#include <pthread.h>
#include <stdlib.h>
#include <string.h>
#include <dirent.h>
#include <sys/ioctl.h>
#include <sys/resource.h>
#include <sys/stat.h>
#include <sys/statfs.h>
#include <sys/uio.h>
#include <sys/syscall.h>
#include <termios.h>
#include <unistd.h>
#include <stdio.h>
#include "atomic.h"
#include "lock.h"
#include "kstat.h"
#include "nonos.h"
#include "fd.h"

#define VFS_MAGIC 0x4E4F5646u
#define VFS_HDR 20
#define VFS_BODY 24
#define VFS_TIMEOUT_MS 30000
#define VFS_MAX_DATA 65536
#define VFS_MAX_PAYLOAD 65536

enum { OP_OPEN = 1, OP_CLOSE, OP_READ, OP_WRITE, OP_STAT, OP_LIST,
       OP_MKDIR = 8, OP_UNLINK, OP_RENAME, OP_RMDIR, OP_TRUNCATE = 13, OP_CHMOD = 15,
       OP_USAGE = 14, OP_SEEK = 16, OP_SETTIMES = 27 };
/* In an OP_SETTIMES payload: leave this time as the store has it. */
#define VFS_TIME_OMIT UINT64_MAX
enum { VO_CREATE = 1, VO_TRUNC = 2, VO_APPEND = 4, VO_WRITE = 16 };

#define MSOW_CHUNK 240

static volatile int table_lock[1];
static struct nonos_ofd *table[NONOS_FD_MAX];
static unsigned char cloexec[NONOS_FD_MAX];
static char cwd[NONOS_PATH_MAX + 1] = "/";
static volatile int cwd_lock[1];
static uint32_t vfs_port;
static unsigned file_mode_mask = 022;

extern hidden char __nonos_start_cwd[256];

/* ------------------------------------------------------------ table */

hidden struct nonos_ofd *__nonos_ofd_new(int kind)
{
	struct nonos_ofd *o = calloc(1, sizeof *o);
	if (!o) return 0;
	o->refs = 1;
	o->kind = kind;
	return o;
}

static long vfs_call(uint32_t pid, uint16_t op, const void *body, size_t blen,
                     void *out, size_t outcap);

/* The pid every vfs_pool request carries: the calling thread, which
 * the service checks against the sender of the kernel and refuses (EACCES) if it
 * is that of anyone else. A handle opened on one thread and used on another is
 * sent with the thread using it, never with those of the opener: the service keys
 * handles by the caller (by thread at 551bbd3470, by process once
 * vfs/handles-per-process lands), never by what the payload claims. */
static uint32_t current_pid(void)
{
	return (uint32_t)__nonos_trap(MK_GETPID, 0, 0, 0, 0, 0, 0);
}

/* --------------------------------------------- what is open, by name */

/* The store forgets a file the moment its name is unlinked: every handle
 * on it is closed and its bytes wiped (capsule_vfs store/fdtable/unlink.rs).
 * POSIX keeps an unlinked file for whoever still has it open, and programs
 * count on that (a temporary file unlinked as soon as it is made, which
 * Python tempfile.TemporaryFile and SQLite do). So an unlink of a file
 * this process has open moves it instead to a hidden name in the same
 * directory, HIDDEN_PREFIX "<pid>.<n>", which listings leave out, and the
 * last close removes it. A process that ends without closing leaves it
 * behind; a listing that comes across one whose process is gone removes it.
 *
 * Every K_FILE and K_DIR description is on open_files, so a rename can
 * carry what is open under the old name to the new one: fstat, ftruncate
 * and fchdir go by the name.
 *
 * names_lock orders name changes against opens: an open holds it shared
 * from its OPEN until it is on the list, unlink and rename hold it alone
 * from their first look until the list agrees with the store, so neither
 * sees the other half done. files_lock guards the list, path and unlinked. */
#define HIDDEN_PREFIX ".nonos-unlinked."
static pthread_rwlock_t names_lock = PTHREAD_RWLOCK_INITIALIZER;
static volatile int files_lock[1];
static struct nonos_ofd *open_files;
static unsigned long hidden_seq;

static void files_add(struct nonos_ofd *o)
{
	LOCK(files_lock);
	o->next_file = open_files;
	open_files = o;
	UNLOCK(files_lock);
}

/* Takes o off the list. Returns 1 with its hidden name in out when it was
 * the last description of an unlinked file, which the caller removes. */
static int files_remove(struct nonos_ofd *o, char out[NONOS_PATH_MAX + 1])
{
	int last = 0;
	LOCK(files_lock);
	for (struct nonos_ofd **p = &open_files; *p; p = &(*p)->next_file)
		if (*p == o) { *p = o->next_file; break; }
	if (o->unlinked) {
		last = 1;
		for (struct nonos_ofd *x = open_files; x && last; x = x->next_file)
			if (x->unlinked && !strcmp(x->path, o->path)) last = 0;
		if (last) strcpy(out, o->path);
	}
	UNLOCK(files_lock);
	return last;
}

/* the name of the o now, copied under files_lock (a rename may change it). */
static void ofd_path(struct nonos_ofd *o, char out[NONOS_PATH_MAX + 1])
{
	LOCK(files_lock);
	strcpy(out, o->path);
	UNLOCK(files_lock);
}

hidden void __nonos_ofd_path(struct nonos_ofd *o, char out[NONOS_PATH_MAX + 1])
{
	ofd_path(o, out);
}

static long vfs_path_op(uint16_t op, const char *path);
hidden long __nonos_lock_fcntl(struct nonos_ofd *o, int cmd, struct flock *fl);
hidden long __nonos_lock_flock(struct nonos_ofd *o, int op);
hidden void __nonos_locks_fd_closed(struct nonos_ofd *o);
hidden void __nonos_locks_released(struct nonos_ofd *o);
hidden void __nonos_locks_rename(const char *from, const char *to);

static void ofd_release(struct nonos_ofd *o)
{
	if (o->kind == K_FILE || o->kind == K_DIR) {
		char gone[NONOS_PATH_MAX + 1];
		__nonos_locks_released(o);
		int last = files_remove(o, gone);
		/* vfs_call puts the pid first; the body is the handle alone. */
		if (o->kind == K_FILE) vfs_call(current_pid(), OP_CLOSE, &o->handle, sizeof o->handle, 0, 0);
		if (last) vfs_path_op(OP_UNLINK, gone);
	} else if (o->kind == K_SOCKET) {
		extern hidden void __nonos_sock_release(struct nonos_ofd *);
		__nonos_sock_release(o);
	} else if (o->kind == K_PIPE_R || o->kind == K_PIPE_W) {
		__nonos_pipe_drop(o->pipe, o->kind == K_PIPE_R);
		__nonos_pipe_unhold(o->pipe);
	} else if (o->kind == K_UNIX) {
		extern hidden void __nonos_unix_release(struct nonos_ofd *);
		__nonos_unix_release(o);
	}
	free(o->list);
	free(o);
}

hidden void __nonos_ofd_put(struct nonos_ofd *o)
{
	if (a_fetch_add(&o->refs, -1) == 1) ofd_release(o);
}

static void init_std(void)
{
	static int done;
	/* Acquire and release on done, so a thread that sees it set also sees
	 * the table entries and cwd written before it. */
	if (__atomic_load_n(&done, __ATOMIC_ACQUIRE)) return;
	LOCK(table_lock);
	if (!__atomic_load_n(&done, __ATOMIC_RELAXED)) {
		static struct nonos_ofd in, out;
		in.refs = out.refs = 1 << 30;   /* never released */
		in.kind = K_STDIN;  in.flags = O_RDONLY;
		out.kind = K_STDOUT; out.flags = O_WRONLY;
		table[0] = &in;
		table[1] = &out;
		table[2] = &out;
		out.refs++;
		if (__nonos_start_cwd[0] == '/') {
			strncpy(cwd, __nonos_start_cwd, NONOS_PATH_MAX);
			cwd[NONOS_PATH_MAX] = 0;
		}
		__atomic_store_n(&done, 1, __ATOMIC_RELEASE);
	}
	UNLOCK(table_lock);
}

hidden struct nonos_ofd *__nonos_fd_get(int fd)
{
	struct nonos_ofd *o = 0;
	init_std();
	if ((unsigned)fd >= NONOS_FD_MAX) return 0;
	LOCK(table_lock);
	o = table[fd];
	if (o) a_inc(&o->refs);
	UNLOCK(table_lock);
	return o;
}

hidden unsigned long __nonos_limit(int res);

hidden int __nonos_fd_install(struct nonos_ofd *o, int min, int cx)
{
	unsigned long lim = __nonos_limit(RLIMIT_NOFILE);
	int top = lim < NONOS_FD_MAX ? (int)lim : NONOS_FD_MAX;
	init_std();
	if (min < 0 || min >= NONOS_FD_MAX) return -EINVAL;
	if (min >= top) return -EMFILE;
	LOCK(table_lock);
	for (int fd = min; fd < top; fd++) {
		if (!table[fd]) {
			table[fd] = o;
			cloexec[fd] = !!cx;
			UNLOCK(table_lock);
			return fd;
		}
	}
	UNLOCK(table_lock);
	return -EMFILE;
}

static long fd_close(int fd)
{
	struct nonos_ofd *o;
	init_std();
	if ((unsigned)fd >= NONOS_FD_MAX) return -EBADF;
	LOCK(table_lock);
	o = table[fd];
	table[fd] = 0;
	UNLOCK(table_lock);
	if (!o) return -EBADF;
	__nonos_locks_fd_closed(o);
	__nonos_ofd_put(o);
	return 0;
}

static long fd_dup(int old, int new, int cx, int exact)
{
	struct nonos_ofd *o = __nonos_fd_get(old), *gone = 0;
	if (!o) return -EBADF;
	if (!exact) {
		int fd = __nonos_fd_install(o, new, cx);
		if (fd < 0) __nonos_ofd_put(o);
		return fd;
	}
	if ((unsigned)new >= NONOS_FD_MAX) { __nonos_ofd_put(o); return -EBADF; }
	if (old == new) { __nonos_ofd_put(o); return new; }
	LOCK(table_lock);
	gone = table[new];
	table[new] = o;
	cloexec[new] = !!cx;
	UNLOCK(table_lock);
	if (gone) __nonos_locks_fd_closed(gone);
	if (gone) __nonos_ofd_put(gone);
	return new;
}

/* ------------------------------------------------------------ paths */

static int normalise(const char *in, char out[NONOS_PATH_MAX + 1])
{
	char buf[2 * (NONOS_PATH_MAX + 1)];
	size_t n = 0;
	const char *p = in;
	if (strlen(in) >= sizeof buf) return -ENAMETOOLONG;
	buf[n++] = '/';
	while (*p) {
		while (*p == '/') p++;
		if (!*p) break;
		const char *e = strchr(p, '/');
		size_t l = e ? (size_t)(e - p) : strlen(p);
		if (l == 2 && p[0] == '.' && p[1] == '.' && n > 1) {
			buf[n] = 0;
			int rc = __nonos_dotdot_dir(buf);
			if (rc) return rc;
			while (n > 1 && buf[n - 1] != '/') n--;
			if (n > 1) n--;
		} else if (!(l == 1 && p[0] == '.') && !(l == 2 && p[0] == '.' && p[1] == '.')) {
			if (n > 1) buf[n++] = '/';
			if (n + l >= sizeof buf) return -ENAMETOOLONG;
			memcpy(buf + n, p, l);
			n += l;
		}
		p += l;
	}
	if (n > 1 && buf[n - 1] == '/') n--;
	if (n > NONOS_PATH_MAX) return -ENAMETOOLONG;
	memcpy(out, buf, n);
	out[n] = 0;
	return 0;
}

hidden int __nonos_resolve(int dirfd, const char *path, char out[NONOS_PATH_MAX + 1])
{
	char joined[2 * (NONOS_PATH_MAX + 1) + 2];
	init_std();
	if (!path) return -EFAULT;
	if (!*path) return -ENOENT;
	if (strlen(path) > NONOS_PATH_MAX) return -ENAMETOOLONG;
	if (path[0] == '/') return normalise(path, out);
	if (dirfd == AT_FDCWD) {
		LOCK(cwd_lock);
		strcpy(joined, cwd);
		UNLOCK(cwd_lock);
	} else {
		struct nonos_ofd *d = __nonos_fd_get(dirfd);
		if (!d) return -EBADF;
		if (d->kind != K_DIR) { __nonos_ofd_put(d); return -ENOTDIR; }
		strcpy(joined, d->path);
		__nonos_ofd_put(d);
	}
	strcat(joined, "/");
	strcat(joined, path);
	return normalise(joined, out);
}

/* ------------------------------------------------------------ vfs_pool */

static long vfs_call(uint32_t pid, uint16_t op, const void *body, size_t blen,
                     void *out, size_t outcap)
{
	size_t txn = VFS_HDR + 4 + blen, rxn = VFS_BODY + outcap;
	unsigned char *tx, *rx;
	long n, rc;
	if (4 + blen > VFS_MAX_PAYLOAD) return -EMSGSIZE;
	/* Looked up once and shared by every thread: an acquire load, and a
	 * release store when found or when it has gone stale. */
	uint32_t port = __atomic_load_n(&vfs_port, __ATOMIC_ACQUIRE);
	if (!port) {
		if (__nonos_service_port("vfs_pool", &port)) return -EIO;
		__atomic_store_n(&vfs_port, port, __ATOMIC_RELEASE);
	}
	tx = malloc(txn + rxn);
	if (!tx) return -ENOMEM;
	rx = tx + txn;
	uint32_t magic = VFS_MAGIC, plen = 4 + blen;
	uint16_t ver = 1, zero16 = 0;
	uint32_t zero32 = 0;
	memcpy(tx, &magic, 4);
	memcpy(tx + 4, &ver, 2);
	memcpy(tx + 6, &op, 2);
	memcpy(tx + 8, &zero16, 2);
	memcpy(tx + 10, &zero16, 2);
	memcpy(tx + 12, &zero32, 4);
	memcpy(tx + 16, &plen, 4);
	memcpy(tx + 20, &pid, 4);
	if (blen) memcpy(tx + 24, body, blen);
	n = __nonos_ipc_call(port, tx, txn, rx, rxn, VFS_TIMEOUT_MS);
	if (n < VFS_BODY) {
		/* The port may be stale (vfs_pool restarted): look it up again
		 * next time. A failed call is EIO, as a failed device is. */
		__atomic_store_n(&vfs_port, 0, __ATOMIC_RELEASE);
		free(tx);
		return n < 0 && n == -ETIMEDOUT ? -ETIMEDOUT : -EIO;
	}
	int32_t status;
	memcpy(&status, rx + 20, 4);
	/* The status must be 0 or a negative errno; anything else is a service
	 * that is broken or lying, and is never read as a count. */
	if (status > 0 || status < -4095 || status == -117 /* EUCLEAN */) {
		rc = -EIO;
	} else if (status) {
		rc = status;
	} else {
		/* A body bigger than the buffer of the caller is more than any op
		 * answers (a READ returns at most what it asked for): refuse it
		 * rather than return a count past what was copied. */
		rc = n - VFS_BODY;
		if (out && rc > (long)outcap) rc = -EIO;
		else if (out && rc) memcpy(out, rx + VFS_BODY, rc);
	}
	free(tx);
	return rc;
}

/* pid u32 is added by vfs_call; these build what follows it. */
static size_t put_path(unsigned char *b, const char *path)
{
	size_t l = strlen(path);
	b[0] = l;
	memcpy(b + 1, path, l);
	return 1 + l;
}

struct vstat {
	uint64_t size;
	uint32_t flags, mode;
	uint64_t mtime_ms, atime_ms, ino;
	int has_mode;
};
/* The flag bits of STAT (capsule_vfs server/handlers/stat.rs). */
#define VFS_DIR 1
#define VFS_WRITABLE 2

/* The store keeps no entry for a directory that only holds what a package
 * put under it (/usr/lib/python3.14/lib-dynload holds just its README): STAT
 * says ENOENT for it, while LIST, and so readdir, shows it as a directory.
 * A path is a directory when anything is stored beneath it, the same rule
 * children() applies to listings, so stat agrees with readdir. */
static long implicit_dir(const char *path, struct vstat *st)
{
	unsigned char body[1 + NONOS_PATH_MAX];
	size_t l = strlen(path);
	if (l >= NONOS_PATH_MAX || !strcmp(path, "/")) return -ENOENT;
	char under[NONOS_PATH_MAX + 1];
	memcpy(under, path, l);
	under[l] = '/';
	under[l + 1] = 0;
	unsigned char *buf = malloc(VFS_MAX_DATA);
	if (!buf) return -ENOMEM;
	long n = vfs_call(current_pid(), OP_LIST, body, put_path(body, under), buf, VFS_MAX_DATA);
	free(buf);
	if (n <= 0) return n < 0 && n != -ENOENT ? n : -ENOENT;
	st->size = 0;
	st->flags = 1;
	st->mtime_ms = st->atime_ms = st->ino = 0;
	st->mode = 0755;
	st->has_mode = 0;
	return 0;
}

static long vfs_stat(const char *path, struct vstat *st)
{
	unsigned char body[1 + NONOS_PATH_MAX], out[48];
	size_t bl = put_path(body, path);
	long n = vfs_call(current_pid(), OP_STAT, body, bl, out, sizeof out);
	if (n == -ENOENT) return implicit_dir(path, st);
	if (n < 0) return n;
	if (n < 12) return -EIO;
	memcpy(&st->size, out, 8);
	memcpy(&st->flags, out + 8, 4);
	/* Modified, then accessed: a store that sends no access time has it
	 * read as the modification, while a 0 that is sent is 1970, as set. */
	st->mtime_ms = st->ino = 0; /* and no inode number until the reply carries one */
	if (n >= 20) memcpy(&st->mtime_ms, out + 12, 8);
	if (n >= 28) memcpy(&st->atime_ms, out + 20, 8); else st->atime_ms = st->mtime_ms;
	if (n >= 44) memcpy(&st->ino, out + 36, 8);
	st->mode = st->flags & VFS_WRITABLE ? 0644 : 0444;
	st->has_mode = n >= 48;
	if (st->has_mode) {
		memcpy(&st->mode, out + 44, 4);
		st->mode &= st->flags & VFS_WRITABLE ? 0777 : 0555;
	}
	return 0;
}

static long vfs_path_op(uint16_t op, const char *path)
{
	unsigned char body[1 + NONOS_PATH_MAX];
	return vfs_call(current_pid(), op, body, put_path(body, path), 0, 0);
}

/* One time of a utimensat pair as the milliseconds of the store: UTIME_NOW the
 * wall clock, UTIME_OMIT the word that keeps it. The store counts from
 * 1970, so an earlier time is EINVAL rather than wrapped. */
static long time_word(const struct timespec *t, uint64_t *out)
{
	if (t->tv_nsec == UTIME_OMIT) { *out = VFS_TIME_OMIT; return 0; }
	if (t->tv_nsec == UTIME_NOW) { *out = __nonos_now_wall_ms(); return 0; }
	if (t->tv_nsec < 0 || t->tv_nsec >= 1000000000 || t->tv_sec < 0) return -EINVAL;
	if ((uint64_t)t->tv_sec > (VFS_TIME_OMIT - 1) / 1000 - 1) return -EINVAL;
	*out = (uint64_t)t->tv_sec * 1000 + t->tv_nsec / 1000000;
	return 0;
}

static long missing(const char *path);

/* utimensat on a resolved path: times NULL is both now, as Linux has it. */
static long do_utimens(const char *path, const struct timespec *ts)
{
	static const struct timespec now[2] = { { 0, UTIME_NOW }, { 0, UTIME_NOW } };
	unsigned char body[1 + NONOS_PATH_MAX + 16];
	uint64_t w[2];
	long rc;
	if (!ts) ts = now;
	if ((rc = time_word(&ts[0], &w[0])) || (rc = time_word(&ts[1], &w[1]))) return rc;
	size_t bl = put_path(body, path);
	memcpy(body + bl, w, 16);
	rc = vfs_call(current_pid(), OP_SETTIMES, body, bl + 16, 0, 0);
	if (rc == -ENOENT) return missing(path);
	return rc < 0 ? rc : 0;
}

/* ------------------------------------------------------------ statfs */

/* statfs and fstatfs: one store holds every file, so every path and every
 * descriptor reports it, as vfs USAGE gives it. Its blocks are the clients'
 * byte budget and those free what is left of it, 4 KiB each; its file nodes
 * the store name ceiling and those not taken. To a caller outside the
 * Linux personality trees the free part reads low, never high
 * (capsule_vfs store/fdtable/usage.rs). A store whose answer has no budget
 * in it, or a free part past the budget, is EIO. */
#define NONOS_STORE_MAGIC 0x4e4f4e53   /* "NONS" */
#define NONOS_ST_FLAGS (0x20 | 4 | 2)   /* ST_VALID, ST_NODEV, ST_NOSUID */
static long do_statfs(struct statfs *f)
{
	unsigned char r[64];
	uint32_t files, max;
	uint64_t budget, free_bytes;
	long n = vfs_call(current_pid(), OP_USAGE, 0, 0, r, sizeof r);
	if (n < 0) return n;
	if (n < 32) return -EIO;
	memcpy(&files, r, 4);
	memcpy(&max, r + 12, 4);
	memcpy(&budget, r + 16, 8);
	memcpy(&free_bytes, r + 24, 8);
	if (free_bytes > budget) return -EIO;
	memset(f, 0, sizeof *f);
	f->f_type = NONOS_STORE_MAGIC;
	f->f_bsize = f->f_frsize = 4096;
	f->f_blocks = budget / 4096;
	f->f_bfree = f->f_bavail = free_bytes / 4096;
	f->f_files = max;
	f->f_ffree = files < max ? max - files : 0;
	f->f_namelen = 255;
	f->f_flags = NONOS_ST_FLAGS;
	return 0;
}

/* ------------------------------------------------------------ stat */

#define NONOS_UID 1000
#define NONOS_GID 1000

static uint64_t path_ino(const char *p)
{
	uint64_t h = 1469598103934665603ull;
	for (; *p; p++) h = (h ^ (unsigned char)*p) * 1099511628211ull;
	return h ? h : 1;
}

/* The size of the store is unsigned 64-bit, off_t is signed: a size off_t cannot
 * hold is EOVERFLOW, as stat gives for a file too large to describe, and the
 * block count is computed so that no addition can overflow. */
static long fill_kstat(struct kstat *k, const char *path, const struct vstat *v, int isdir)
{
	if (!isdir && v->size > INT64_MAX) return -EOVERFLOW;
	memset(k, 0, sizeof *k);
	k->st_dev = 1;
	k->st_ino = v->ino ? v->ino : path_ino(path);
	k->st_nlink = isdir ? 2 : 1;
	/* Execute bits describe the file. They confer no native execution
	 * authority, and writable paths still require the store write flag. */
	k->st_mode = isdir ? (S_IFDIR | (v->has_mode ? v->mode : 0755)) : (S_IFREG | v->mode);
	k->st_uid = NONOS_UID;
	k->st_gid = NONOS_GID;
	k->st_size = isdir ? 0 : v->size;
	k->st_blksize = 4096;
	k->st_blocks = k->st_size / 512 + (k->st_size % 512 != 0);
	/* The store keeps no change time: the modification stands for it, as
	 * nothing but a write or truncate changes a file there. */
	k->st_mtime_sec = k->st_ctime_sec = v->mtime_ms / 1000;
	k->st_mtime_nsec = k->st_ctime_nsec = (v->mtime_ms % 1000) * 1000000;
	k->st_atime_sec = v->atime_ms / 1000;
	k->st_atime_nsec = (v->atime_ms % 1000) * 1000000;
	return 0;
}

/* The devices the library answers for itself: the store keeps none. Each
 * is Linux memory device of the same name, with its 1:minor number,
 * which programs compare against. A K_NULL description keeps the minor in
 * its handle. */
enum { DEV_NULL = NONOS_DEV_NULL_MINOR, DEV_ZERO = NONOS_DEV_ZERO_MINOR, DEV_FULL = 7, DEV_RANDOM = 8, DEV_URANDOM = 9 };
static const struct { const char *path; unsigned minor; } devices[] = {
	{ "/dev/null", DEV_NULL },       /* reads end at once, writes go nowhere */
	{ "/dev/zero", DEV_ZERO },       /* reads give zeros, writes go nowhere */
	{ "/dev/full", DEV_FULL },       /* reads give zeros, writes fail ENOSPC */
	{ "/dev/random", DEV_RANDOM },   /* reads give the kernel random bytes */
	{ "/dev/urandom", DEV_URANDOM }, /* the same: The source of NONOS never blocks */
};

/* The device a path names: its minor, or 0 for none. */
static unsigned device_at(const char *path)
{
	for (size_t i = 0; i < sizeof devices / sizeof *devices; i++)
		if (!strcmp(path, devices[i].path)) return devices[i].minor;
	return 0;
}

/* What a path the store has no entry for answers: ENOTDIR when a proper
 * prefix of it is a device or a file, as Linux stops at the first part that
 * is not a directory (/dev/null/x, notes.txt/x); else ENOENT. Asked only
 * after a miss, so a found path costs nothing. */
static long missing(const char *path)
{
	char p[NONOS_PATH_MAX + 1];
	size_t n = strlen(path);
	if (n > NONOS_PATH_MAX) return -ENOENT;
	memcpy(p, path, n + 1);
	for (char *s = strchr(p + 1, '/'); s; s = strchr(s + 1, '/')) {
		struct vstat st;
		*s = 0;
		int file = device_at(p) || (vfs_stat(p, &st) == 0 && !(st.flags & VFS_DIR));
		*s = '/';
		if (file) return -ENOTDIR;
	}
	return -ENOENT;
}

static void fill_device_kstat(struct kstat *k, unsigned minor)
{
	memset(k, 0, sizeof *k);
	k->st_mode = S_IFCHR | 0666;
	k->st_rdev = (1 << 8) | minor;
	k->st_ino = minor;
	k->st_nlink = 1;
	k->st_uid = NONOS_UID; k->st_gid = NONOS_GID;
	k->st_blksize = 4096;
}

/* read(2) of a device: what it gives, as the do of Linux. */
static long device_read(struct nonos_ofd *o, void *buf, size_t len)
{
	switch (o->handle) {
	case DEV_NULL:
		return 0;
	case DEV_ZERO: case DEV_FULL:
		memset(buf, 0, len);
		return len;
	default: {
		/* /dev/random and /dev/urandom: CRND, 4096 bytes a call. */
		size_t done = 0;
		while (done < len) {
			size_t k = len - done > 4096 ? 4096 : len - done;
			long g = __nonos_trap(CRYPTO_RANDOM, (long)((char *)buf + done), k, 0, 0, 0, 0);
			if (g < 0) return done ? (long)done : g;
			done += k;
		}
		return done;
	}
	}
}

static long stat_path_mode(const char *path, struct kstat *k, int *has_mode)
{
	struct vstat v;
	if (has_mode) *has_mode = 0;
	unsigned dev = device_at(path);
	if (dev) {
		fill_device_kstat(k, dev);
		return 0;
	}
	if (!strcmp(path, "/")) {
		memset(&v, 0, sizeof v);
		return fill_kstat(k, path, &v, 1);
	}
	long rc = vfs_stat(path, &v);
	if (rc) return rc == -ENOENT ? missing(path) : rc;
	if (has_mode) *has_mode = v.has_mode;
	return fill_kstat(k, path, &v, v.flags & VFS_DIR);
}

static long stat_path(const char *path, struct kstat *k)
{
	return stat_path_mode(path, k, 0);
}

static long stat_fd(struct nonos_ofd *o, struct kstat *k)
{
	switch (o->kind) {
	case K_FILE:
	case K_DIR: {
		char now[NONOS_PATH_MAX + 1];
		ofd_path(o, now);
		return stat_path(now, k);
	}
	case K_SOCKET: case K_UNIX:
		memset(k, 0, sizeof *k);
		k->st_mode = S_IFSOCK | 0777;
		k->st_nlink = 1;
		k->st_uid = NONOS_UID; k->st_gid = NONOS_GID;
		k->st_blksize = 4096;
		return 0;
	case K_NULL:
		fill_device_kstat(k, o->handle);
		return 0;
	case K_TIMER: case K_EPOLL: case K_EVENT:
		/* The anonymous inode of Linux: no file type, owner read and write. */
		memset(k, 0, sizeof *k);
		k->st_mode = 0600;
		k->st_nlink = 1;
		k->st_uid = NONOS_UID; k->st_gid = NONOS_GID;
		k->st_blksize = 4096;
		return 0;
	case K_PIPE_R: case K_PIPE_W:
		memset(k, 0, sizeof *k);
		k->st_mode = S_IFIFO | 0600;
		k->st_nlink = 1;
		k->st_uid = NONOS_UID; k->st_gid = NONOS_GID;
		k->st_blksize = 4096;
		return 0;
	default:
		memset(k, 0, sizeof *k);
		k->st_mode = S_IFCHR | 0620;
		k->st_nlink = 1;
		k->st_uid = NONOS_UID; k->st_gid = NONOS_GID;
		k->st_blksize = 4096;
		return 0;
	}
}

/* ------------------------------------------------------------ open */

/* OP_LIST answers every stored path that begins with the prefix, whole and
 * at every depth: the directory itself, everything beneath it, and siblings
 * that only share the prefix ("/tmp/ab" when listing "/tmp/a"). This keeps
 * the entries of the directory, as capsule_linux dir_children.rs does and
 * The readdir of Rust std does: names under "<dir>/" (under "/" for the root),
 * cut to their first component, each once, a directory when the store marks
 * it with a trailing '/' or anything is stored beneath it. The result is
 * written back over the listing in the same <len><name>[/] form, which is
 * never longer than the input, so getdents reads it unchanged. */
static size_t children(const char *dir, unsigned char *buf, size_t len)
{
	size_t dl = strlen(dir), in = 0, out = 0;
	if (dl == 1) dl = 0;            /* the root: names start "/" */
	while (in < len) {
		size_t l = buf[in];
		if (in + 1 + l > len) break;
		const char *name = (const char *)buf + in + 1;
		in += 1 + l;
		/* "<dir>/<component>[/<more>][/]" */
		if (l < dl + 2 || memcmp(name, dir, dl) || name[dl] != '/') continue;
		const char *c = name + dl + 1;
		size_t rest = l - dl - 1, cl = 0;
		while (cl < rest && c[cl] != '/') cl++;
		if (!cl) continue;
		int is_dir = cl < rest;     /* a '/' follows: marked, or has children */
		/* Already kept? Then at most it learns it is a directory. */
		size_t at = 0, found = (size_t)-1;
		while (at < out) {
			size_t el = buf[at], en = el && buf[at + el] == '/' ? el - 1 : el;
			if (en == cl && !memcmp(buf + at + 1, c, cl)) { found = at; break; }
			at += 1 + el;
		}
		if (found != (size_t)-1) {
			size_t el = buf[found];
			if (is_dir && buf[found + el] != '/') {
				/* Grow the entry by its '/': shift what follows up one. Never
				 * past `in`, since the source entry just read was longer. */
				memmove(buf + found + 1 + el + 1, buf + found + 1 + el, out - (found + 1 + el));
				buf[found + 1 + el] = '/';
				buf[found]++;
				out++;
			}
			continue;
		}
		/* out + 1 + cl + 1 <= in: the component and its '/' are shorter
		 * than the full name they come from, which held "<dir>/" too. */
		memmove(buf + out + 1, c, cl);
		buf[out] = cl + is_dir;
		if (is_dir) buf[out + 1 + cl] = '/';
		out += 1 + cl + is_dir;
	}
	return out;
}

/* The whole listing of a directory. One LIST carries at most VFS_MAX_DATA bytes,
 * and the store leaves out with no error whatever does not fit (abi
 * services.toml, LIST), so a large directory, or a small one with much
 * stored beneath it, reads short from one call: a program would not see
 * some of its entries (the importer of Python misses whole packages). The
 * store prefix is a plain string prefix, so a reply that came back near
 * the cap is asked again narrower, the prefix with each next character, and
 * so on down, until each reply is whole. A prefix that is a whole child
 * name followed by '/' is not narrowed: everything under it belongs to that
 * one child, already known. Names whose next character is outside ASCII
 * are found only if the wider reply had them. */
#define LIST_FULL (VFS_MAX_DATA - 1 - 255)

struct listing {
	unsigned char *buf;
	size_t len, cap;
};

/* Keep a child once, as a directory if any sighting says so. */
static int listing_add(struct listing *k, const unsigned char *name, size_t nl, int is_dir)
{
	for (size_t at = 0; at < k->len;) {
		size_t el = k->buf[at], en = el && k->buf[at + el] == '/' ? el - 1 : el;
		if (en == nl && !memcmp(k->buf + at + 1, name, nl)) {
			if (is_dir && en == el) {
				if (k->len + 1 > k->cap) {
					unsigned char *g = realloc(k->buf, k->cap * 2);
					if (!g) return -ENOMEM;
					k->buf = g; k->cap *= 2;
				}
				memmove(k->buf + at + 1 + el + 1, k->buf + at + 1 + el, k->len - (at + 1 + el));
				k->buf[at + 1 + el] = '/';
				k->buf[at]++;
				k->len++;
			}
			return 0;
		}
		at += 1 + el;
	}
	while (k->len + 2 + nl > k->cap) {
		unsigned char *g = realloc(k->buf, k->cap * 2);
		if (!g) return -ENOMEM;
		k->buf = g; k->cap *= 2;
	}
	k->buf[k->len] = nl + !!is_dir;
	memcpy(k->buf + k->len + 1, name, nl);
	if (is_dir) k->buf[k->len + 1 + nl] = '/';
	k->len += 1 + nl + !!is_dir;
	return 0;
}

static long list_prefix(struct listing *k, const char *dir, char *prefix, size_t pl,
                        size_t children_from, unsigned char *scratch)
{
	unsigned char body[1 + NONOS_PATH_MAX];
	long n = vfs_call(current_pid(), OP_LIST, body, put_path(body, prefix), scratch, VFS_MAX_DATA);
	if (n < 0) return n;
	int full = n > LIST_FULL;
	size_t m = children(dir, scratch, n);
	for (size_t at = 0; at < m;) {
		size_t el = scratch[at];
		int d = el && scratch[at + el] == '/';
		long rc = listing_add(k, scratch + at + 1, el - d, d);
		if (rc) return rc;
		at += 1 + el;
	}
	if (!full || pl >= NONOS_PATH_MAX) return 0;
	if (pl > children_from && prefix[pl - 1] == '/') return 0;   /* "<dir>/<child>/" */
	for (int c = 0x20; c < 0x7f; c++) {
		prefix[pl] = c;
		prefix[pl + 1] = 0;
		long rc = list_prefix(k, dir, prefix, pl + 1, children_from, scratch);
		if (rc) { prefix[pl] = 0; return rc; }
	}
	prefix[pl] = 0;
	return 0;
}

/* The children of directory `dir` into k, which the caller frees. */
static long list_dir(const char *dir, struct listing *k)
{
	char prefix[NONOS_PATH_MAX + 2];
	k->buf = malloc(4096);
	k->len = 0;
	k->cap = 4096;
	unsigned char *scratch = malloc(VFS_MAX_DATA);
	if (!k->buf || !scratch) { free(k->buf); free(scratch); k->buf = 0; return -ENOMEM; }
	/* "<dir>/", where the names of its children begin ("/" for the root): no
	 * sibling that only shares the name of the directory comes back with it. */
	size_t pl = strlen(dir);
	memcpy(prefix, dir, pl + 1);
	if (pl > 1) { prefix[pl++] = '/'; prefix[pl] = 0; }
	long rc = list_prefix(k, dir, prefix, pl, pl, scratch);
	free(scratch);
	if (rc) { free(k->buf); k->buf = 0; }
	return rc;
}

static long load_listing(struct nonos_ofd *o)
{
	struct listing k;
	long rc = list_dir(o->path, &k);
	if (rc) return rc;
	o->list = k.buf;
	o->list_len = k.len;
	o->list_pos = 0;
	return 0;
}

/* The device that names the terminal of the process (tty_stream). */
#define TTY_DEVICE "/dev/tty"
static int tty_stream(void);

static long do_open(int dirfd, const char *upath, int flags, mode_t mode)
{
	char path[NONOS_PATH_MAX + 1];
	struct vstat v;
	long rc = __nonos_resolve(dirfd, upath, path);
	int acc = flags & O_ACCMODE;
	(void)mode;
	if (rc) return rc;
	/* O_PATH keeps only O_DIRECTORY, O_NOFOLLOW and O_CLOEXEC, as Linux does; served as a read-only open. */
	if (flags & O_PATH) acc = O_RDONLY, flags = O_RDONLY | (flags & (O_DIRECTORY | O_NOFOLLOW | O_CLOEXEC));
	unsigned dev = device_at(path);
	if (dev) {
		/* The store has no devices; these the library answers itself. */
		if (flags & O_DIRECTORY) return -ENOTDIR;
		if ((flags & O_CREAT) && (flags & O_EXCL)) return -EEXIST;
		struct nonos_ofd *o = __nonos_ofd_new(K_NULL);
		if (!o) return -ENOMEM;
		o->handle = dev;
		o->flags = flags & (O_ACCMODE | O_APPEND | O_NONBLOCK);
		strcpy(o->path, path);
		rc = __nonos_fd_install(o, 0, flags & O_CLOEXEC);
		if (rc < 0) __nonos_ofd_put(o);
		return rc;
	}

	if (!strcmp(path, TTY_DEVICE)) {
		/* The terminal of the process: the Terminal its standard streams are
		 * on. A process whose streams are not on one has none (ENXIO, as
		 * Linux answers a process without a controlling terminal). */
		if (flags & O_DIRECTORY) return -ENOTDIR;
		if ((flags & O_CREAT) && (flags & O_EXCL)) return -EEXIST;
		if (tty_stream() < 0) return -ENXIO;
		struct nonos_ofd *o = __nonos_ofd_new(K_TTY);
		if (!o) return -ENOMEM;
		o->flags = flags & (O_ACCMODE | O_APPEND | O_NONBLOCK);
		strcpy(o->path, path);
		rc = __nonos_fd_install(o, 0, flags & O_CLOEXEC);
		if (rc < 0) __nonos_ofd_put(o);
		return rc;
	}

	int is_dir = !strcmp(path, "/"), exists = is_dir;
	/* A write needs the owner-write bit of the file: looked at here, and asked of the store by VO_WRITE. */
	if (!is_dir) {
		rc = vfs_stat(path, &v);
		if (rc == 0) { exists = 1; is_dir = v.flags & VFS_DIR; }
		else if (rc != -ENOENT) return rc;
		if (exists && !is_dir && acc != O_RDONLY && !(v.flags & VFS_WRITABLE)) return -EACCES;
		/* Neither found nor made under a file: the store, which keeps
		 * paths whole, would make notes.txt/x. */
		if (!exists && missing(path) == -ENOTDIR) return -ENOTDIR;
	}
	if ((flags & O_CREAT) && (flags & O_EXCL) && exists) return -EEXIST;
	if ((flags & O_DIRECTORY) && !is_dir) return exists ? -ENOTDIR : -ENOENT;
	if (is_dir) {
		if (acc != O_RDONLY) return -EISDIR;
		struct nonos_ofd *o = __nonos_ofd_new(K_DIR);
		if (!o) return -ENOMEM;
		o->flags = flags & (O_ACCMODE | O_NONBLOCK);
		strcpy(o->path, path);
		rc = load_listing(o);
		if (rc) { free(o); return rc; }
		files_add(o);
		rc = __nonos_fd_install(o, 0, flags & O_CLOEXEC);
		if (rc < 0) __nonos_ofd_put(o);
		return rc;
	}
	if (acc == O_RDONLY && !exists && !(flags & O_CREAT)) return -ENOENT;

	struct nonos_ofd *o = __nonos_ofd_new(K_FILE);
	if (!o) return -ENOMEM;
	uint32_t vflags = 0;
	if (flags & O_CREAT) vflags |= VO_CREATE;
	if ((flags & O_TRUNC) && acc != O_RDONLY) vflags |= VO_TRUNC;
	if (flags & O_APPEND) vflags |= VO_APPEND;
	if (acc != O_RDONLY) vflags |= VO_WRITE;
	unsigned char body[1 + NONOS_PATH_MAX + 4];
	size_t bl = put_path(body, path);
	memcpy(body + bl, &vflags, 4);
	bl += 4;
	uint32_t handle;
	pthread_rwlock_rdlock(&names_lock);
	rc = vfs_call(current_pid(), OP_OPEN, body, bl, &handle, sizeof handle);
	if (rc >= 0 && rc < 4) rc = -EIO;
	if (rc < 0) {
		pthread_rwlock_unlock(&names_lock);
		free(o);
		return rc == -EISDIR && acc != O_RDONLY ? -EISDIR : rc;
	}
	o->handle = handle;
	o->flags = flags & (O_ACCMODE | O_APPEND | O_NONBLOCK);
	strcpy(o->path, path);
	files_add(o);
	pthread_rwlock_unlock(&names_lock);
	rc = __nonos_fd_install(o, 0, flags & O_CLOEXEC);
	if (rc < 0) __nonos_ofd_put(o);
	return rc;
}

/* ------------------------------------------------------------ read/write */

/* ------------------------------------------------------------- terminal */

/* The line discipline of the Terminal, which tcgetattr reads and tcsetattr sets.
 * The Terminal edits, echoes and sends each line itself (capsule_terminal,
 * event/fg_cooked.rs). A program changes it with the two private modes the
 * Linux personality sends for its guests (capsule_linux, console/tty_rules.rs):
 * ?7727 hands the program keys raw, sent when ICANON goes off, and ?7728
 * stops the echo, sent when ECHO goes off. The input mapping (ISTRIP, IGNCR,
 * ICRNL, INLCR) is applied here to what a read of the terminal returns, so
 * Enter, which the Terminal sends raw as a carriage return, reads as a
 * newline under ICRNL as it does on Linux. Every other setting is kept and
 * given back but changes nothing: Ctrl+C ends the program while the Terminal
 * edits lines and arrives as its byte once keys are raw, whatever ISIG says;
 * a read waits for one byte whatever VMIN and VTIME say; the Terminal does
 * its own output processing. */
struct tty_mode {           /* the struct termios of the kernel, which TCGETS copies */
	uint32_t iflag, oflag, cflag, lflag;
	uint8_t line, cc[19];
};

/* The defaults of Linux for a new terminal, as the Linux personality starts from. */
static struct tty_mode tty = {
	.iflag = ICRNL | IXON,
	.oflag = OPOST | ONLCR,
	.cflag = B38400 | CS8 | CREAD | HUPCL,
	.lflag = ISIG | ICANON | ECHO | ECHOE | ECHOK | ECHOCTL | ECHOKE | IEXTEN,
	.cc = { [VINTR] = 3, [VQUIT] = 0x1c, [VERASE] = 0x7f, [VKILL] = 0x15, [VEOF] = 4,
	        [VTIME] = 0, [VMIN] = 1, [VSTART] = 0x11, [VSTOP] = 0x13, [VSUSP] = 0x1a,
	        [VREPRINT] = 0x12, [VDISCARD] = 0xf, [VWERASE] = 0x17, [VLNEXT] = 0x16 },
};
static volatile int tty_lock[1];

/* The answer of the kernel for one of the three standard streams. */
static int stream_is_tty(int stream)
{
	return __nonos_trap(MK_TTY_QUERY, stream, 0, 0, 0, 0, 0) >= 0;
}

/* Which of the standard streams of the process is on the Terminal (stdin
 * first): -1 for none. */
static int tty_stream(void)
{
	for (int s = 0; s <= 2; s++)
		if (stream_is_tty(s)) return s;
	return -1;
}

/* Whether descriptor fd, open on o, is the Terminal. MkTtyQuery knows the
 * three standard streams by number; a descriptor duplicated from one of
 * them (dup(0) is 3) is the same stream, found by its description: stdin,
 * or stdout, which stderr shares. */
static int is_tty(const struct nonos_ofd *o, int fd)
{
	if (o->kind == K_STDIN) return stream_is_tty(0);
	if (o->kind == K_STDOUT) return stream_is_tty(fd == 2 ? 2 : 1);
	if (o->kind == K_TTY) return 1;
	return 0;
}

static long console_write(const void *buf, size_t len);

static long tty_get(void *arg)
{
	LOCK(tty_lock);
	memcpy(arg, &tty, sizeof tty);
	UNLOCK(tty_lock);
	return 0;
}

/* Input already sent by the Terminal and not yet read, discarded. MSRD
 * never waits: it answers 0 when nothing is queued for the caller
 * (src/syscall/microkernel/proc_stdin/read.rs), so this ends, and does not
 * hold tty_lock waiting for a key. */
/* the peeked input of stdin (console_read, below): a discard takes it too. */
static volatile int peek_lock[1];
static size_t peek_len, peek_at;

static void tty_discard_input(void)
{
	char junk[256];
	LOCK(peek_lock);
	peek_len = peek_at = 0;
	UNLOCK(peek_lock);
	while (__nonos_trap(MK_STDIN_READ, (long)junk, sizeof junk, 0, 0, 0, 0) > 0)
		;
}

static long tty_set(unsigned long req, const void *arg)
{
	struct tty_mode now;
	char seq[16];
	size_t n = 0;
	memcpy(&now, arg, sizeof now);
	LOCK(tty_lock);
	if ((tty.lflag ^ now.lflag) & ICANON) {
		memcpy(seq + n, now.lflag & ICANON ? "\33[?7727l" : "\33[?7727h", 8);
		n += 8;
	}
	if ((tty.lflag ^ now.lflag) & ECHO) {
		memcpy(seq + n, now.lflag & ECHO ? "\33[?7728l" : "\33[?7728h", 8);
		n += 8;
	}
	/* The Terminal reads a switch from the output of the program, so one with
	 * its stdout elsewhere (`> f`) cannot change the editing or the echo:
	 * that is an error, not a setting that silently does nothing. */
	if (n && (!stream_is_tty(1) || console_write(seq, n) != (long)n)) {
		UNLOCK(tty_lock);
		return -EIO;
	}
	if (req == TCSETSF) tty_discard_input();
	tty.oflag = now.oflag;
	tty.cflag = now.cflag;
	tty.lflag = now.lflag;
	tty.line = now.line;
	memcpy(tty.cc, now.cc, sizeof tty.cc);
	/* A read maps its input by iflag without the lock. */
	__atomic_store_n(&tty.iflag, now.iflag, __ATOMIC_RELAXED);
	UNLOCK(tty_lock);
	return 0;
}

/* buf[0..n), read from the terminal, mapped in place as c_iflag says; how
 * many bytes are left. */
static size_t tty_map_input(unsigned char *buf, size_t n)
{
	uint32_t i = __atomic_load_n(&tty.iflag, __ATOMIC_RELAXED);
	size_t kept = 0;
	for (size_t at = 0; at < n; at++) {
		unsigned char c = i & ISTRIP ? buf[at] & 0x7f : buf[at];
		if (c == '\r' && (i & IGNCR)) continue;
		if (c == '\r' && (i & ICRNL)) c = '\n';
		else if (c == '\n' && (i & INLCR)) c = '\r';
		buf[kept++] = c;
	}
	return kept;
}

/* Whether mapping could change these bytes, so a plain read of a file given
 * as stdin does not ask the kernel whether stdin is a terminal. */
static int tty_input_maps(const unsigned char *buf, size_t n)
{
	uint32_t i = __atomic_load_n(&tty.iflag, __ATOMIC_RELAXED);
	for (size_t at = 0; at < n; at++) {
		if ((i & ISTRIP) && buf[at] >= 0x80) return 1;
		if (buf[at] == '\r' && (i & (IGNCR | ICRNL))) return 1;
		if (buf[at] == '\n' && (i & INLCR)) return 1;
	}
	return 0;
}

/* Input a readiness check took off stdin ahead of a read (poll.c), handed
 * out before anything new; and whether it found stdin closed. The bytes
 * are kept as the Terminal sent them: c_iflag maps them when read. */
static volatile int peek_lock[1];
static unsigned char peek[4096];
static size_t peek_len, peek_at;
static int peek_closed;

/* 1 when a read would find input now, -1 when stdin is closed (a read ends
 * at once), 0 when neither. */
hidden int __nonos_console_ready(void)
{
	int r = 0;
	LOCK(peek_lock);
	if (peek_at < peek_len) r = 1;
	else if (peek_closed) r = -1;
	else {
		long n = __nonos_trap(MK_STDIN_READ, (long)peek, sizeof peek, 0, 0, 0, 0);
		if (n > 0) { peek_len = n; peek_at = 0; r = 1; }
		else if (n < 0) { peek_closed = 1; r = -1; }
	}
	UNLOCK(peek_lock);
	return r;
}

/* What a readiness check kept, up to len; -1 when it kept nothing and
 * stdin is open, 0 when it is closed. */
static long peek_take(void *buf, size_t len)
{
	long r = -1;
	LOCK(peek_lock);
	if (peek_at < peek_len) {
		size_t n = len < peek_len - peek_at ? len : peek_len - peek_at;
		memcpy(buf, peek + peek_at, n);
		peek_at += n;
		r = n;
	} else if (peek_closed) {
		r = 0;
	}
	UNLOCK(peek_lock);
	return r;
}

static long console_read(struct nonos_ofd *o, void *buf, size_t len)
{
	if (!len) return 0;
	for (;;) {
		long r = peek_take(buf, len);
		if (r == 0) return 0;           /* closed, as a readiness check found */
		if (r < 0) r = __nonos_trap(MK_STDIN_READ, (long)buf, len, 0, 0, 0, 0);
		if (r > 0 && tty_input_maps(buf, r) && stream_is_tty(0))
			r = tty_map_input(buf, r);  /* may leave nothing: IGNCR */
		if (r > 0) return r;
		if (r < 0) return 0;            /* the launcher closed stdin */
		if (ofd_flags(o) & O_NONBLOCK) return -EAGAIN;
		__nonos_trap(MK_YIELD, 0, 0, 0, 0, 0, 0);
	}
}

static long console_write(const void *buf, size_t len)
{
	const unsigned char *p = buf;
	size_t done = 0;
	while (done < len) {
		size_t n = len - done > MSOW_CHUNK ? MSOW_CHUNK : len - done;
		long r = __nonos_trap(MK_STDOUT_WRITE, (long)(p + done), n, 0, 0, 0, 0);
		if (r < 0) return done ? (long)done : -EIO;
		done += n;
	}
	return done;
}

/* A read of a regular file returns what was asked for unless the file ends
 * first, as Linux does: READ carries at most VFS_MAX_DATA bytes, so a
 * larger read is several, and stops at the first that comes back short. */
static long file_read(struct nonos_ofd *o, void *buf, size_t len)
{
	size_t done = 0;
	while (done < len) {
		size_t want = len - done < VFS_MAX_DATA ? len - done : VFS_MAX_DATA;
		uint32_t b[2] = { o->handle, (uint32_t)want };
		long r = vfs_call(current_pid(), OP_READ, b, sizeof b, (char *)buf + done, want);
		if (r < 0) return done ? (long)done : r;
		done += r;
		if ((size_t)r < want) break;
	}
	return done;
}

static long file_seek(struct nonos_ofd *o, long off, int whence);

/* The largest file of the store (capsule_vfs store/fdtable/types.rs
 * MAX_FILE_BYTES, 256 MiB): a seek may go past it, as the may of Linux, and the
 * write that would carry a file past it is refused (EFBIG). */
#ifndef VFS_MAX_FILE
#define VFS_MAX_FILE (1UL << 28)
#endif

static long file_write(struct nonos_ofd *o, const void *buf, size_t len)
{
	const size_t chunk = VFS_MAX_PAYLOAD - 4 - 4;
	size_t done = 0;
	unsigned char *body;
	unsigned long fsize = __nonos_limit(RLIMIT_FSIZE);
	if (!len) return 0;
	if (fsize != RLIM_INFINITY) {
		/* Where this write lands, then how much of it fits under the limit.
		 * NONOS sends no SIGXFSZ; the write that cannot fit at all fails
		 * with EFBIG, as Linux does once the signal is ignored. */
		long pos = (ofd_flags(o) & O_APPEND) ? file_seek(o, 0, SEEK_END) : file_seek(o, 0, SEEK_CUR);
		if (pos < 0) return pos;
		if ((unsigned long)pos >= fsize) return -EFBIG;
		if (len > fsize - pos) len = fsize - pos;
	}
	body = malloc(4 + (len < chunk ? len : chunk));
	if (!body) return -ENOMEM;
	while (done < len) {
		size_t n = len - done < chunk ? len - done : chunk;
		uint32_t wrote = 0;
		memcpy(body, &o->handle, 4);
		memcpy(body + 4, (const char *)buf + done, n);
		long r = vfs_call(current_pid(), OP_WRITE, body, 4 + n, &wrote, 4);
		if (r == -ENOSPC) {
			/* The store refuses a write that would carry a file past its
			 * largest (VFS_MAX_FILE) as a full store, whole. Linux writes
			 * what fits under the largest file of a filesystem and refuses the
			 * rest with EFBIG: so the same, and ENOSPC only for a store
			 * that is full. */
			long pos = (ofd_flags(o) & O_APPEND) ? file_seek(o, 0, SEEK_END) : file_seek(o, 0, SEEK_CUR);
			if (pos >= 0 && (unsigned long)pos + n > VFS_MAX_FILE) {
				if ((unsigned long)pos >= VFS_MAX_FILE) { free(body); return done ? (long)done : -EFBIG; }
				n = VFS_MAX_FILE - pos;
				r = vfs_call(current_pid(), OP_WRITE, body, 4 + n, &wrote, 4);
				if (r >= 0 && r >= 4 && wrote <= n) { done += wrote; break; }
			}
		}
		if (r < 0) { free(body); return done ? (long)done : r; }
		/* A reply short of the count, or claiming more than was sent, is a
		 * broken service: never let it push the total past len. */
		if (r < 4 || wrote > n) { free(body); return done ? (long)done : -EIO; }
		done += wrote;
		if (wrote < n) break;
	}
	free(body);
	return done;
}

static long file_seek(struct nonos_ofd *o, long off, int whence)
{
	unsigned char b[4 + 1 + 8];
	uint64_t pos;
	if (whence != SEEK_SET && whence != SEEK_CUR && whence != SEEK_END) return -EINVAL;
	memcpy(b, &o->handle, 4);
	b[4] = whence;
	memcpy(b + 5, &off, 8);
	long r = vfs_call(current_pid(), OP_SEEK, b, sizeof b, &pos, 8);
	if (r < 0) return r;
	if (r < 8) return -EIO;
	/* An unsigned position past what a long holds would come back negative,
	 * and read as an errno: refuse it as lseek does for an offset off_t
	 * cannot represent. */
	if (pos > LONG_MAX) return -EOVERFLOW;
	return (long)pos;
}

/* Where o next read or write falls, and its size: for a lock
 * SEEK_CUR and SEEK_END (locks.c). */
hidden long __nonos_ofd_tell(struct nonos_ofd *o)
{
	LOCK(o->pos_lock);
	long r = file_seek(o, 0, SEEK_CUR);
	UNLOCK(o->pos_lock);
	return r;
}

hidden long __nonos_ofd_size(struct nonos_ofd *o)
{
	struct kstat k;
	long rc = stat_fd(o, &k);
	return rc ? rc : (long)k.st_size;
}

static long ofd_read(struct nonos_ofd *o, void *buf, size_t len)
{
	if ((ofd_flags(o) & O_ACCMODE) == O_WRONLY) return -EBADF;
	switch (o->kind) {
	case K_STDIN: case K_TTY: return console_read(o, buf, len);
	case K_FILE: return file_read(o, buf, len);
	case K_DIR: return -EISDIR;
	case K_SOCKET: return __nonos_sock_recv(o, buf, len, 0);
	case K_PIPE_R: return __nonos_pipe_get(o->pipe, ofd_flags(o) & O_NONBLOCK, buf, len);
	case K_UNIX: return __nonos_unix_recv(o, buf, len, 0, 0);
	case K_NULL: return device_read(o, buf, len);
	case K_TIMER: return __nonos_timer_read(o, buf, len);
	case K_EPOLL: return -EINVAL;     /* as Linux: an epoll set is never read */
	case K_EVENT: return __nonos_event_read(o, buf, len);
	default: return -EBADF;
	}
}

static long ofd_write(struct nonos_ofd *o, const void *buf, size_t len)
{
	if ((ofd_flags(o) & O_ACCMODE) == O_RDONLY) return -EBADF;
	switch (o->kind) {
	case K_STDOUT: case K_TTY: return console_write(buf, len);
	case K_FILE: return file_write(o, buf, len);
	case K_SOCKET: return __nonos_sock_send(o, buf, len, 0);
	case K_PIPE_W: return __nonos_pipe_put(o->pipe, ofd_flags(o) & O_NONBLOCK, buf, len);
	case K_UNIX: return __nonos_unix_send(o, buf, len, 0);
	case K_NULL: return o->handle == DEV_FULL ? -ENOSPC : (long)len;
	case K_TIMER: return -EINVAL;     /* as Linux: a timerfd is only read */
	case K_EPOLL: return -EINVAL;
	case K_EVENT: return __nonos_event_write(o, buf, len);
	default: return -EBADF;
	}
}

static long file_seek(struct nonos_ofd *o, long off, int whence);

/* Puts a file offset back by n, for bytes read that a copy did not
 * write. */
static void do_lseek_back(int fd, long n)
{
	struct nonos_ofd *o = __nonos_fd_get(fd);
	if (!o) return;
	if (o->kind == K_FILE) {
		LOCK(o->pos_lock);
		file_seek(o, -n, SEEK_CUR);
		UNLOCK(o->pos_lock);
	}
	__nonos_ofd_put(o);
}

static long do_rw(int fd, void *buf, size_t len, int write)
{
	struct nonos_ofd *o = __nonos_fd_get(fd);
	if (!o) return -EBADF;
	int locked = o->kind == K_FILE;
	if (locked) LOCK(o->pos_lock);
	long r = write ? ofd_write(o, buf, len) : ofd_read(o, buf, len);
	if (locked) UNLOCK(o->pos_lock);
	__nonos_ofd_put(o);
	return r;
}

static long do_rwv(int fd, const struct iovec *iov, int cnt, int write)
{
	long total = 0;
	if (cnt < 0 || cnt > IOV_MAX) return -EINVAL;
	for (int i = 0; i < cnt; i++) {
		if (!iov[i].iov_len) continue;
		long r = do_rw(fd, iov[i].iov_base, iov[i].iov_len, write);
		if (r < 0) return total ? total : r;
		total += r;
		if ((size_t)r < iov[i].iov_len) break;
	}
	return total;
}

/* pread/pwrite move the offset of the description and put it back, all under
 * pos_lock, which read, write and lseek on the description also take, so no
 * other thread sees the moved offset: vfs_pool has no positioned read or
 * write. */
static long do_prw(int fd, void *buf, size_t len, long off, int write)
{
	struct nonos_ofd *o = __nonos_fd_get(fd);
	long r, was;
	if (!o) return -EBADF;
	if (o->kind != K_FILE) { __nonos_ofd_put(o); return -ESPIPE; }
	if (off < 0) { __nonos_ofd_put(o); return -EINVAL; }
	LOCK(o->pos_lock);
	was = file_seek(o, 0, SEEK_CUR);
	if (was < 0) { r = was; goto out; }
	r = file_seek(o, off, SEEK_SET);
	if (r >= 0) r = write ? ofd_write(o, buf, len) : ofd_read(o, buf, len);
	file_seek(o, was, SEEK_SET);
out:
	UNLOCK(o->pos_lock);
	__nonos_ofd_put(o);
	return r;
}

/* sendfile and copy_file_range: Linux copies inside the kernel; here the
 * library reads from one descriptor and writes to the other, a chunk at a
 * time, with the same rules for offsets and partial transfers. A write that
 * takes less than a chunk ends the call, and what was read past it is given
 * back: by not moving *off, or by seeking the source back. */
#define COPY_CHUNK 65536

static int is_kind(int fd, int kind)
{
	struct nonos_ofd *o = __nonos_fd_get(fd);
	if (!o) return -EBADF;
	int r = o->kind == kind;
	__nonos_ofd_put(o);
	return r;
}

static long copy_fds(int in, long *in_off, int out, long *out_off, size_t count)
{
	unsigned char *buf = malloc(count < COPY_CHUNK ? (count ? count : 1) : COPY_CHUNK);
	if (!buf) return -ENOMEM;
	long done = 0;
	while ((size_t)done < count) {
		size_t want = count - done < COPY_CHUNK ? count - done : COPY_CHUNK;
		long n = in_off ? do_prw(in, buf, want, *in_off, 0) : do_rw(in, buf, want, 0);
		if (n <= 0) { if (!done) done = n; break; }
		long w = out_off ? do_prw(out, buf, n, *out_off, 1) : do_rw(out, buf, n, 1);
		if (w < 0) {
			/* Nothing of this chunk went: the source goes back to before it. */
			if (!in_off) do_lseek_back(in, n);
			if (!done) done = w;
			break;
		}
		if (in_off) *in_off += w;
		else if (w < n) do_lseek_back(in, n - w);
		if (out_off) *out_off += w;
		done += w;
		if (w < n || n < (long)want) break;
	}
	free(buf);
	return done;
}

static long do_sendfile(int out, int in, long *off, size_t count)
{
	/* As Linux: the source is a file that can be read at an offset; the
	 * destination may be anything written to. */
	int r = is_kind(in, K_FILE);
	if (r < 0) return r;
	if (!r) return -EINVAL;
	if ((r = is_kind(out, K_DIR)) < 0) return r;
	if (r) return -EBADF;
	if (off && *off < 0) return -EINVAL;
	return copy_fds(in, off, out, 0, count);
}

static long do_copy_file_range(int in, long *in_off, int out, long *out_off, size_t len, unsigned flags)
{
	if (flags) return -EINVAL;
	int a = is_kind(in, K_FILE), b = is_kind(out, K_FILE);
	if (a < 0) return a;
	if (b < 0) return b;
	if (!a || !b) return -EINVAL;
	if ((in_off && *in_off < 0) || (out_off && *out_off < 0)) return -EINVAL;
	return copy_fds(in, in_off, out, out_off, len);
}

/* ------------------------------------------------------------ directories */

struct dirent64_k {
	uint64_t d_ino;
	int64_t d_off;
	unsigned short d_reclen;
	unsigned char d_type;
	char d_name[];
};

static long put_dirent(char *out, size_t cap, size_t *at, const char *dir,
                       const char *name, size_t nlen, int type, long next)
{
	size_t rec = (offsetof(struct dirent64_k, d_name) + nlen + 1 + 7) & ~(size_t)7;
	char full[2 * (NONOS_PATH_MAX + 1)];
	if (*at + rec > cap) return 0;
	struct dirent64_k *d = (void *)(out + *at);
	snprintf(full, sizeof full, "%s/%.*s", dir, (int)nlen, name);
	d->d_ino = path_ino(full);
	d->d_off = next;
	d->d_reclen = rec;
	d->d_type = type;
	memcpy(d->d_name, name, nlen);
	d->d_name[nlen] = 0;
	*at += rec;
	return 1;
}

/* Whose a hidden name (take_name) is: "<prefix><pid>.<n>" gives the pid,
 * any other name -1. */
static long hidden_pid(const char *name, size_t nl)
{
	unsigned long pid = 0;
	size_t i = sizeof HIDDEN_PREFIX - 1;
	if (nl <= i || memcmp(name, HIDDEN_PREFIX, i)) return -1;
	for (; i < nl && name[i] >= '0' && name[i] <= '9' && pid <= 0xffffffffUL; i++)
		pid = pid * 10 + (name[i] - '0');
	if (i == sizeof HIDDEN_PREFIX - 1 || i >= nl || name[i] != '.' || pid > 0xffffffffUL) return -1;
	return pid;
}

/* "<dir>/<name>" into full: 0, or -ENAMETOOLONG. */
static long join_path(char *full, const char *dir, const char *name, size_t nl)
{
	size_t dl = strlen(dir);
	if (dl + 1 + nl > NONOS_PATH_MAX) return -ENAMETOOLONG;
	memcpy(full, dir, dl);
	if (dl > 1) full[dl++] = '/';
	memcpy(full + dl, name, nl);
	full[dl + nl] = 0;
	return 0;
}

/* A hidden name (take_name) whose process is gone: remove the file, which
 * nobody can have open any more. */
static void sweep_hidden(const char *dir, const char *name, size_t nl)
{
	char full[NONOS_PATH_MAX + 1];
	long pid = hidden_pid(name, nl);
	if (pid < 0) return;
	if ((unsigned long)pid == __nonos_pid || __nonos_trap(MK_PID_ALIVE, pid, 0, 0, 0, 0, 0) == 1) return;
	if (join_path(full, dir, name, nl)) return;
	vfs_path_op(OP_UNLINK, full);
}

/* Positions: 0 is ".", 1 is "..", then 2 + the byte offset in the listing.
 * pos_lock keeps the listing and the position from a seek (dir_seek) on
 * another thread. */
static long do_getdents(int fd, char *out, size_t cap)
{
	struct nonos_ofd *o = __nonos_fd_get(fd);
	size_t at = 0;
	if (!o) return -EBADF;
	if (o->kind != K_DIR) { __nonos_ofd_put(o); return -ENOTDIR; }
	LOCK(o->pos_lock);
	if (o->list_pos == 0) {
		if (!put_dirent(out, cap, &at, o->path, ".", 1, DT_DIR, 1)) goto small;
		o->list_pos = 1;
	}
	if (o->list_pos == 1) {
		if (!put_dirent(out, cap, &at, o->path, "..", 2, DT_DIR, 2)) goto small;
		o->list_pos = 2;
	}
	while (o->list_pos - 2 < o->list_len) {
		size_t p = o->list_pos - 2;
		size_t l = o->list[p];
		if (p + 1 + l > o->list_len) { o->list_pos = o->list_len + 2; break; }
		const char *name = (const char *)o->list + p + 1;
		int type = DT_REG;
		size_t nl = l;
		if (nl && name[nl - 1] == '/') { nl--; type = DT_DIR; }
		/* Never hand an app a name that is not one path component: an empty
		 * name, "." or ".." from the service would send a recursive walk
		 * round in circles or out of its tree. */
		if (!nl || (nl == 1 && name[0] == '.') || (nl == 2 && name[0] == '.' && name[1] == '.')
		    || memchr(name, '/', nl) || memchr(name, 0, nl)) {
			o->list_pos += 1 + l;
			continue;
		}
		/* A file unlinked while open (take_name) is no longer in its
		 * directory; one whose process has gone is removed. */
		if (type == DT_REG && nl > sizeof HIDDEN_PREFIX - 1
		    && !memcmp(name, HIDDEN_PREFIX, sizeof HIDDEN_PREFIX - 1)) {
			sweep_hidden(o->path, name, nl);
			o->list_pos += 1 + l;
			continue;
		}
		if (!put_dirent(out, cap, &at, o->path, name, nl, type, p + 1 + l + 2)) {
			if (!at) goto small;
			break;
		}
		o->list_pos += 1 + l;
	}
	UNLOCK(o->pos_lock);
	__nonos_ofd_put(o);
	return at;
small:
	UNLOCK(o->pos_lock);
	__nonos_ofd_put(o);
	return at ? (long)at : -EINVAL;
}

/* lseek on a directory, under pos_lock. Its positions are the ones
 * getdents hands out in d_off. 0, the start (rewinddir), reads the
 * directory afresh, so entries made or removed since the open show, as on
 * Linux; any other position must be one getdents gave (seekdir with what
 * telldir said), else EINVAL. SEEK_CUR 0 tells the position. */
static long dir_seek(struct nonos_ofd *o, long off, int whence)
{
	if (whence == SEEK_CUR && off == 0) return o->list_pos;
	if (whence != SEEK_SET || off < 0) return -EINVAL;
	if (off == 0) {
		char path[NONOS_PATH_MAX + 1];
		struct listing k;
		ofd_path(o, path);
		long rc = list_dir(path, &k);
		if (rc) return rc;
		free(o->list);
		o->list = k.buf;
		o->list_len = k.len;
		o->list_pos = 0;
		return 0;
	}
	if (off <= 2) { o->list_pos = off; return off; }
	for (size_t p = 0;; p += 1 + o->list[p]) {
		if (p + 2 == (unsigned long)off) { o->list_pos = off; return off; }
		if (p >= o->list_len) return -EINVAL;
	}
}

/* ------------------------------------------------------------ the rest */

static long do_fcntl(int fd, int cmd, long arg)
{
	struct nonos_ofd *o;
	long r = 0;
	switch (cmd) {
	case F_DUPFD:         return fd_dup(fd, arg, 0, 0);
	case F_DUPFD_CLOEXEC: return fd_dup(fd, arg, 1, 0);
	case F_GETFD:
		if (!(o = __nonos_fd_get(fd))) return -EBADF;
		r = cloexec[fd] ? FD_CLOEXEC : 0;
		__nonos_ofd_put(o);
		return r;
	case F_SETFD:
		if (!(o = __nonos_fd_get(fd))) return -EBADF;
		cloexec[fd] = !!(arg & FD_CLOEXEC);
		__nonos_ofd_put(o);
		return 0;
	case F_GETFL:
		if (!(o = __nonos_fd_get(fd))) return -EBADF;
		r = ofd_flags(o);
		__nonos_ofd_put(o);
		return r;
	case F_SETFL:
		if (!(o = __nonos_fd_get(fd))) return -EBADF;
		ofd_flags_set(o, O_APPEND | O_NONBLOCK, arg & (O_APPEND | O_NONBLOCK));
		__nonos_ofd_put(o);
		return 0;
	case F_GETPIPE_SZ: case F_SETPIPE_SZ:
		/* Linux answers EBADF for a descriptor that is not a pipe. */
		if (!(o = __nonos_fd_get(fd))) return -EBADF;
		r = o->kind == K_PIPE_R || o->kind == K_PIPE_W
		    ? __nonos_pipe_size(o->pipe, cmd == F_GETPIPE_SZ ? -1 : (int)arg < 0 ? LONG_MAX : (int)arg)
		    : -EBADF;
		__nonos_ofd_put(o);
		return r;
	case F_GETLK: case F_SETLK: case F_SETLKW:
	case F_OFD_GETLK: case F_OFD_SETLK: case F_OFD_SETLKW:
		if (!(o = __nonos_fd_get(fd))) return -EBADF;
		r = arg ? __nonos_lock_fcntl(o, cmd, (struct flock *)arg) : -EFAULT;
		__nonos_ofd_put(o);
		return r;
	default:
		return -EINVAL;
	}
}

static long do_ioctl(int fd, unsigned long req, long arg)
{
	struct nonos_ofd *o = __nonos_fd_get(fd);
	long r;
	if (!o) return -EBADF;
	switch (req) {
	case TIOCGWINSZ:
		r = o->kind == K_STDIN || o->kind == K_STDOUT || o->kind == K_TTY
		    ? __nonos_trap(MK_TTY_QUERY, o->kind == K_STDIN ? 0 : o->kind == K_TTY ? tty_stream()
		                   : fd == 2 ? 2 : 1, 0, 0, 0, 0, 0)
		    : -ENOTTY;
		if (r >= 0) {
			struct winsize *w = (void *)arg;
			w->ws_row = (r >> 16) & 0xffff;
			w->ws_col = r & 0xffff;
			w->ws_xpixel = w->ws_ypixel = 0;
			r = 0;
		} else {
			r = -ENOTTY;
		}
		break;
	case FIONBIO:
		if (*(int *)arg) ofd_flags_set(o, 0, O_NONBLOCK);
		else ofd_flags_set(o, O_NONBLOCK, 0);
		r = 0;
		break;
	case TCGETS:
		r = is_tty(o, fd) ? tty_get((void *)arg) : -ENOTTY;
		break;
	case TCSETS: case TCSETSW: case TCSETSF:
		/* TCSETSW waits for output to drain: every write to the Terminal
		 * has already reached it when it returns. */
		r = is_tty(o, fd) ? tty_set(req, (const void *)arg) : -ENOTTY;
		break;
	case TCSBRK:
		/* tcdrain (a non-zero argument); a break (zero) has no meaning on
		 * the Terminal and sends nothing, as the pty does of Linux. */
		r = is_tty(o, fd) ? 0 : -ENOTTY;
		break;
	case TCFLSH:
		if (!is_tty(o, fd)) { r = -ENOTTY; break; }
		if (arg != TCIFLUSH && arg != TCOFLUSH && arg != TCIOFLUSH) { r = -EINVAL; break; }
		if (arg != TCOFLUSH) tty_discard_input();
		r = 0;                  /* output is never held back to discard */
		break;
	case FIONREAD:
		if (o->kind == K_PIPE_R || o->kind == K_UNIX) { *(int *)arg = __nonos_pipe_unread(o->pipe); r = 0; }
		else if (o->kind == K_NULL) { *(int *)arg = 0; r = 0; }
		else r = o->kind == K_FILE || o->kind == K_DIR ? -ENOTTY : -EINVAL;
		break;
	default:
		r = o->kind == K_FILE || o->kind == K_DIR ? -ENOTTY : -EINVAL;
	}
	__nonos_ofd_put(o);
	return r;
}

static long do_access(int dirfd, const char *upath, int mode)
{
	char path[NONOS_PATH_MAX + 1];
	struct kstat k;
	long rc = __nonos_resolve(dirfd, upath, path);
	if (rc) return rc;
	if ((rc = stat_path(path, &k))) return rc;
	/* Everything a process can name it may read; a file is writable as
	 * its mode says (fill_kstat). Nothing in the store can be executed by
	 * path. */
	if ((mode & W_OK) && !S_ISDIR(k.st_mode) && !(k.st_mode & S_IWUSR)) return -EACCES;
	if ((mode & X_OK) && !S_ISDIR(k.st_mode)) return -EACCES;
	return 0;
}

/* Whether this process has path open as a file (under files_lock). */
static int open_here(const char *path)
{
	for (struct nonos_ofd *x = open_files; x; x = x->next_file)
		if (x->kind == K_FILE && !x->unlinked && !strcmp(x->path, path)) return 1;
	return 0;
}

/* Under names_lock held alone: take the name `path` away from a file. One
 * this process has open moves to a hidden name, kept until its last close;
 * any other is unlinked. */
static long take_name(const char *path)
{
	LOCK(files_lock);
	int held = open_here(path);
	UNLOCK(files_lock);
	if (!held) return vfs_path_op(OP_UNLINK, path);
	char moved_to[NONOS_PATH_MAX + 1];
	const char *slash = strrchr(path, '/');
	size_t dl = slash - path;
	int n = snprintf(moved_to, sizeof moved_to, "%.*s/" HIDDEN_PREFIX "%u.%lu", (int)dl, path,
	                 (unsigned)__nonos_pid, __atomic_add_fetch(&hidden_seq, 1, __ATOMIC_RELAXED));
	if (n < 0 || (size_t)n >= sizeof moved_to) return -ENAMETOOLONG;
	unsigned char body[2 * (1 + NONOS_PATH_MAX)];
	size_t bl = put_path(body, path);
	bl += put_path(body + bl, moved_to);
	long rc = vfs_call(current_pid(), OP_RENAME, body, bl, 0, 0);
	if (rc < 0) return rc;
	LOCK(files_lock);
	for (struct nonos_ofd *x = open_files; x; x = x->next_file)
		if (x->kind == K_FILE && !x->unlinked && !strcmp(x->path, path)) {
			strcpy(x->path, moved_to);
			x->unlinked = 1;
		}
	UNLOCK(files_lock);
	__nonos_locks_rename(path, moved_to);
	return 0;
}

/* Under names_lock held alone: rmdir(2). The store refuses to remove a
 * directory with anything in it, and a file unlinked while open keeps a
 * hidden name in its directory until its last close (take_name), while
 * Linux removes a directory once its files are unlinked, open or not. So
 * when the store says ENOTEMPTY and every entry left is a hidden name, this
 * the move up of process to the parent directory, where they wait out their
 * last close (and move on up if that one is removed too); those of a
 * process that has gone are removed; and the directory is asked again. A
 * hidden name of another live process keeps it, as does anything else. */
static long remove_dir(const char *path)
{
	long rc = vfs_path_op(OP_RMDIR, path);
	if (rc != -ENOTEMPTY) return rc;
	const char *slash = strrchr(path, '/');
	char parent[NONOS_PATH_MAX + 1];
	size_t pl = slash - path;
	memcpy(parent, path, pl ? pl : 1);
	parent[pl ? pl : 1] = 0;
	struct listing k;
	if (list_dir(path, &k)) return -ENOTEMPTY;
	for (size_t at = 0; at < k.len; at += 1 + k.buf[at]) {
		const char *name = (const char *)k.buf + at + 1;
		size_t nl = k.buf[at];
		long pid = nl && name[nl - 1] != '/' ? hidden_pid(name, nl) : -1;
		if (pid < 0 || ((unsigned long)pid != __nonos_pid && __nonos_trap(MK_PID_ALIVE, pid, 0, 0, 0, 0, 0) == 1)) {
			free(k.buf);
			return -ENOTEMPTY;
		}
	}
	for (size_t at = 0; at < k.len; at += 1 + k.buf[at]) {
		const char *name = (const char *)k.buf + at + 1;
		size_t nl = k.buf[at];
		char from[NONOS_PATH_MAX + 1], to[NONOS_PATH_MAX + 1];
		if (join_path(from, path, name, nl)) continue;
		if ((unsigned long)hidden_pid(name, nl) != __nonos_pid) {
			vfs_path_op(OP_UNLINK, from);
			continue;
		}
		if (join_path(to, parent, name, nl)) continue;
		unsigned char body[2 * (1 + NONOS_PATH_MAX)];
		size_t bl = put_path(body, from);
		bl += put_path(body + bl, to);
		if (vfs_call(current_pid(), OP_RENAME, body, bl, 0, 0) < 0) continue;
		LOCK(files_lock);
		for (struct nonos_ofd *x = open_files; x; x = x->next_file)
			if (x->kind == K_FILE && x->unlinked && !strcmp(x->path, from)) strcpy(x->path, to);
		UNLOCK(files_lock);
		__nonos_locks_rename(from, to);
	}
	free(k.buf);
	return vfs_path_op(OP_RMDIR, path);
}

/* rename(2): the new name, if taken, is replaced, as POSIX says. The store
 * replaces a file, or an empty directory, in the same RENAME, so no reader
 * finds the name missing in between (vfs: rename as rename(2) does). Two
 * replaces it cannot make alone: a file this process has open, whose
 * handles a replace would close, is first moved to a hidden name
 * (take_name), and a directory holding only such hidden names is cleared
 * first (remove_dir); for those a reader between the steps finds no entry.
 * A store older than the one-step replace refuses a taken name (EEXIST),
 * and the name is then taken away first in the same way. What is open
 * under the old name, or under a directory renamed, follows it. */
static long do_rename(int odir, const char *op, int ndir, const char *np)
{
	char a[NONOS_PATH_MAX + 1], b[NONOS_PATH_MAX + 1];
	unsigned char body[2 * (1 + NONOS_PATH_MAX)];
	struct vstat va, vb;
	long rc;
	if ((rc = __nonos_resolve(odir, op, a))) return rc;
	if ((rc = __nonos_resolve(ndir, np, b))) return rc;
	if (!strcmp(a, "/") || !strcmp(b, "/")) return -EBUSY;
	pthread_rwlock_wrlock(&names_lock);
	if ((rc = vfs_stat(a, &va))) goto out;
	if (!strcmp(a, b)) goto out;          /* the same name: nothing to do */
	size_t al = strlen(a);
	if (!strncmp(b, a, al) && b[al] == '/') { rc = -EINVAL; goto out; }   /* into itself */
	rc = vfs_stat(b, &vb);
	int bdir = 0;
	if (rc == 0) {
		int adir = va.flags & 1;
		bdir = vb.flags & 1;
		if (adir && !bdir) { rc = -ENOTDIR; goto out; }
		if (!adir && bdir) { rc = -EISDIR; goto out; }
		if (!bdir) {
			LOCK(files_lock);
			int held = open_here(b);
			UNLOCK(files_lock);
			if (held && (rc = take_name(b))) goto out;
		}
	} else if (rc != -ENOENT) {
		goto out;
	}
	size_t bl = put_path(body, a);
	bl += put_path(body + bl, b);
	rc = vfs_call(current_pid(), OP_RENAME, body, bl, 0, 0);
	if ((rc == -EEXIST || (rc == -ENOTEMPTY && bdir))
	    && !(rc = bdir ? remove_dir(b) : take_name(b)))
		rc = vfs_call(current_pid(), OP_RENAME, body, bl, 0, 0);
	if (rc < 0) goto out;
	rc = 0;
	LOCK(files_lock);
	for (struct nonos_ofd *x = open_files; x; x = x->next_file) {
		if (x->unlinked) continue;
		if (!strcmp(x->path, a)) {
			strcpy(x->path, b);
		} else if (!strncmp(x->path, a, al) && x->path[al] == '/'
		           && strlen(b) + strlen(x->path + al) <= NONOS_PATH_MAX) {
			char moved[NONOS_PATH_MAX + 1];
			strcpy(moved, b);
			strcat(moved, x->path + al);
			strcpy(x->path, moved);
		}
	}
	UNLOCK(files_lock);
	__nonos_locks_rename(a, b);
out:
	pthread_rwlock_unlock(&names_lock);
	return rc;
}

static long do_truncate_path(const char *path, long size)
{
	unsigned char body[1 + NONOS_PATH_MAX + 8];
	if (size < 0) return -EINVAL;
	size_t bl = put_path(body, path);
	memcpy(body + bl, &size, 8);
	return vfs_call(current_pid(), OP_TRUNCATE, body, bl + 8, 0, 0);
}

static long do_unlinkat(int dirfd, const char *upath, int flags)
{
	char path[NONOS_PATH_MAX + 1];
	long rc = __nonos_resolve(dirfd, upath, path);
	if (rc) return rc;
	if (flags & ~AT_REMOVEDIR) return -EINVAL;
	if (flags & AT_REMOVEDIR) {
		pthread_rwlock_wrlock(&names_lock);
		rc = remove_dir(path);
		pthread_rwlock_unlock(&names_lock);
		return rc;
	}
	struct vstat v;
	if (vfs_stat(path, &v) == 0 && (v.flags & 1)) return -EISDIR;
	pthread_rwlock_wrlock(&names_lock);
	rc = take_name(path);
	pthread_rwlock_unlock(&names_lock);
	return rc;
}

static long do_chdir_path(const char *path)
{
	struct kstat k;
	long rc = stat_path(path, &k);
	if (rc) return rc;
	if (!S_ISDIR(k.st_mode)) return -ENOTDIR;
	LOCK(cwd_lock);
	strcpy(cwd, path);
	UNLOCK(cwd_lock);
	return 0;
}

static long do_getcwd(char *buf, size_t size)
{
	size_t l;
	init_std();
	LOCK(cwd_lock);
	l = strlen(cwd);
	if (size < l + 1) { UNLOCK(cwd_lock); return -ERANGE; }
	memcpy(buf, cwd, l + 1);
	UNLOCK(cwd_lock);
	return l + 1;
}

hidden long __nonos_fstatat(int dirfd, const char *upath, struct kstat *k, int flags)
{
	char path[NONOS_PATH_MAX + 1];
	long rc;
	if ((flags & AT_EMPTY_PATH) && upath && !*upath) {
		struct nonos_ofd *o;
		if (dirfd == AT_FDCWD) {
			init_std();
			LOCK(cwd_lock);
			strcpy(path, cwd);
			UNLOCK(cwd_lock);
			return stat_path(path, k);
		}
		if (!(o = __nonos_fd_get(dirfd))) return -EBADF;
		rc = stat_fd(o, k);
		__nonos_ofd_put(o);
		return rc;
	}
	if ((rc = __nonos_resolve(dirfd, upath, path))) return rc;
	return stat_path(path, k);
}

hidden long __nonos_file_syscall(long n, long a, long b, long c, long d, long e, long f, int *handled)
{
	char path[NONOS_PATH_MAX + 1];
	struct nonos_ofd *o;
	long rc;
	(void)f;
	*handled = 1;
	switch (n) {
	case SYS_read:    return do_rw(a, (void *)b, c, 0);
	case SYS_write:   return do_rw(a, (void *)b, c, 1);
	case SYS_readv:   return do_rwv(a, (void *)b, c, 0);
	case SYS_writev:  return do_rwv(a, (void *)b, c, 1);
	case SYS_sendfile:        return do_sendfile(a, b, (long *)c, d);
	case SYS_copy_file_range: return do_copy_file_range(a, (long *)b, c, (long *)d, e, f);
	case SYS_pread64: return do_prw(a, (void *)b, c, d, 0);
	case SYS_pwrite64:return do_prw(a, (void *)b, c, d, 1);
#ifdef SYS_open
	case SYS_open:    return do_open(AT_FDCWD, (const char *)a, b, c);
#endif
	case SYS_openat:  return do_open(a, (const char *)b, c, d);
#ifdef SYS_creat
	case SYS_creat:   return do_open(AT_FDCWD, (const char *)a, O_CREAT | O_WRONLY | O_TRUNC, b);
#endif
	case SYS_close:   return fd_close(a);
	case SYS_dup:     return fd_dup(a, 0, 0, 0);
#ifdef SYS_dup2
	case SYS_dup2:
		if (a == b) { if (!(o = __nonos_fd_get(a))) return -EBADF; __nonos_ofd_put(o); return b; }
		return fd_dup(a, b, 0, 1);
#endif
	case SYS_dup3:
		if (a == b) return -EINVAL;
		if (c & ~O_CLOEXEC) return -EINVAL;
		return fd_dup(a, b, c & O_CLOEXEC, 1);
	case SYS_lseek:
		if (!(o = __nonos_fd_get(a))) return -EBADF;
		if (o->kind == K_FILE) {
			LOCK(o->pos_lock);
			rc = file_seek(o, b, c);
			UNLOCK(o->pos_lock);
		} else if (o->kind == K_DIR) {
			LOCK(o->pos_lock);
			rc = dir_seek(o, b, c);
			UNLOCK(o->pos_lock);
		} else rc = -ESPIPE;
		__nonos_ofd_put(o);
		return rc;
	case SYS_fstat:
		if (!(o = __nonos_fd_get(a))) return -EBADF;
		rc = stat_fd(o, (struct kstat *)b);
		__nonos_ofd_put(o);
		return rc;
#ifdef SYS_stat
	case SYS_stat:
	case SYS_lstat:
		if ((rc = __nonos_resolve(AT_FDCWD, (const char *)a, path))) return rc;
		return stat_path(path, (struct kstat *)b);
#endif
	case SYS_newfstatat:
		return __nonos_fstatat(a, (const char *)b, (struct kstat *)c, d);
#ifdef SYS_statx
	case SYS_statx:
		return __nonos_statx(a, (const char *)b, c, d, (struct statx *)e);
#endif
	case SYS_getdents64:
		return do_getdents(a, (char *)b, c);
#ifdef SYS_mkdir
	case SYS_mkdir:
		if ((rc = __nonos_resolve(AT_FDCWD, (const char *)a, path))) return rc;
		return vfs_path_op(OP_MKDIR, path);
#endif
	case SYS_mkdirat:
		if ((rc = __nonos_resolve(a, (const char *)b, path))) return rc;
		return vfs_path_op(OP_MKDIR, path);
#ifdef SYS_rmdir
	case SYS_rmdir:
		return do_unlinkat(AT_FDCWD, (const char *)a, AT_REMOVEDIR);
	case SYS_unlink:  return do_unlinkat(AT_FDCWD, (const char *)a, 0);
#endif
	case SYS_unlinkat:return do_unlinkat(a, (const char *)b, c);
#ifdef SYS_rename
	case SYS_rename:  return do_rename(AT_FDCWD, (const char *)a, AT_FDCWD, (const char *)b);
#endif
	case SYS_renameat:return do_rename(a, (const char *)b, c, (const char *)d);
	case SYS_renameat2:
		if (e) return -EINVAL;
		return do_rename(a, (const char *)b, c, (const char *)d);
	case SYS_truncate:
		if ((rc = __nonos_resolve(AT_FDCWD, (const char *)a, path))) return rc;
		return do_truncate_path(path, b);
	case SYS_ftruncate:
		if (!(o = __nonos_fd_get(a))) return -EBADF;
		rc = o->kind != K_FILE ? -EINVAL
		   : (ofd_flags(o) & O_ACCMODE) == O_RDONLY ? -EINVAL
		   : (ofd_path(o, path), do_truncate_path(path, b));
		__nonos_ofd_put(o);
		return rc;
	case SYS_getcwd:  return do_getcwd((char *)a, b);
	case SYS_chdir:
		if ((rc = __nonos_resolve(AT_FDCWD, (const char *)a, path))) return rc;
		return do_chdir_path(path);
	case SYS_fchdir:
		if (!(o = __nonos_fd_get(a))) return -EBADF;
		rc = o->kind == K_DIR ? (ofd_path(o, path), do_chdir_path(path)) : -ENOTDIR;
		__nonos_ofd_put(o);
		return rc;
	case SYS_fcntl:   return do_fcntl(a, b, c);
	case SYS_ioctl:   return do_ioctl(a, b, c);
#ifdef SYS_access
	case SYS_access:  return do_access(AT_FDCWD, (const char *)a, b);
#endif
	case SYS_faccessat:
	case SYS_faccessat2:
		return do_access(a, (const char *)b, c);
	case SYS_fsync:
	case SYS_fdatasync:
		/* A write is in the store when vfs_pool answers it; there is no
		 * further per-file flush to ask for. */
		if (!(o = __nonos_fd_get(a))) return -EBADF;
		rc = o->kind == K_FILE || o->kind == K_DIR ? 0 : -EINVAL;
		__nonos_ofd_put(o);
		return rc;
#ifdef SYS_readlink
	case SYS_readlink:
		if ((rc = __nonos_resolve(AT_FDCWD, (const char *)a, path))) return rc;
		if ((rc = vfs_path_op(OP_STAT, path)) < 0) return rc;
		return -EINVAL;     /* exists, and is not a link: there are none */
#endif
	case SYS_readlinkat:
		if ((rc = __nonos_resolve(a, (const char *)b, path))) return rc;
		if ((rc = vfs_path_op(OP_STAT, path)) < 0) return rc;
		return -EINVAL;
#ifdef SYS_link
	case SYS_link: case SYS_symlink:
#endif
	case SYS_linkat: case SYS_symlinkat:
		return -EPERM;      /* the store has no links */
#ifdef SYS_chown
	case SYS_chown: case SYS_lchown:
#endif
	case SYS_fchown: case SYS_fchownat:
		return __nonos_chown(n, a, b, c, d, e);
#ifdef SYS_chmod
	case SYS_chmod:
#endif
	case SYS_fchmod: case SYS_fchmodat:
		/* The store keeps the nine permission bits (0644 or 0444 alone if it
		 * gives none back) and refuses a write without owner write, but no read
		 * and no change in a directory: taking those from the owner, or a set-ID
		 * or sticky bit it drops, is EPERM. Group and other bits grant nothing. */
		{
			mode_t m = (n == SYS_fchmodat ? c : b) & 07777;
			struct kstat k;
			if (n == SYS_fchmod) {
				if (!(o = __nonos_fd_get(a))) return -EBADF;
				if (o->kind == K_FILE || o->kind == K_DIR) ofd_path(o, path);
				else path[0] = 0;
				__nonos_ofd_put(o);
				if (!path[0]) return -EPERM;
			} else {
				int dfd = n == SYS_fchmodat ? a : AT_FDCWD;
				const char *p = n == SYS_fchmodat ? (const char *)b : (const char *)a;
				if ((rc = __nonos_resolve(dfd, p, path))) return rc;
			}
			int has_mode;
			if ((rc = stat_path_mode(path, &k, &has_mode))) return rc;
			if (m == (k.st_mode & 07777)) return 0;
			int file = S_ISREG(k.st_mode), dir = S_ISDIR(k.st_mode), owner = dir ? 0700 : 0400;
			if (!(file || dir) || (m & 07000) || (m & owner) != owner ||
			    (!has_mode && !(file && (m == 0644 || m == 0444)))) return -EPERM;
			unsigned char body[1 + NONOS_PATH_MAX + 2];
			size_t bl = put_path(body, path);
			uint16_t mode16 = m;
			memcpy(body + bl, &mode16, 2);
			rc = vfs_call(current_pid(), OP_CHMOD, body, bl + 2, 0, 0);
			return rc < 0 ? rc : 0;
		}
	case SYS_umask:
		rc = file_mode_mask;
		file_mode_mask = a & 0777;
		return rc;
	case SYS_utimensat:
		/* the utimes of musl, utime and futimesat all come here: their own
		 * calls are made only when this one is ENOSYS. A null path is
		 * futimens, the file of the descriptor. */
		if (d & ~AT_SYMLINK_NOFOLLOW) return -EINVAL;
		if (!b) {
			if (!(o = __nonos_fd_get(a))) return -EBADF;
			if (o->kind == K_FILE || o->kind == K_DIR) ofd_path(o, path);
			else path[0] = 0;
			__nonos_ofd_put(o);
			if (!path[0]) return -EPERM;
		} else if ((rc = __nonos_resolve(a, (const char *)b, path))) return rc;
		return do_utimens(path, (const struct timespec *)c);
	case SYS_flock:
		if (!(o = __nonos_fd_get(a))) return -EBADF;
		rc = __nonos_lock_flock(o, b);
		__nonos_ofd_put(o);
		return rc;
#ifdef SYS_pipe
	case SYS_pipe:
		return __nonos_pipe_new((int *)a, 0);
#endif
	case SYS_pipe2:
		return __nonos_pipe_new((int *)a, b);
	case SYS_statfs: {
		struct kstat k;
		if ((rc = __nonos_resolve(AT_FDCWD, (const char *)a, path))) return rc;
		if ((rc = stat_path(path, &k))) return rc;
		return do_statfs((struct statfs *)b);
	}
	case SYS_fstatfs:
		if (!(o = __nonos_fd_get(a))) return -EBADF;
		__nonos_ofd_put(o);
		return do_statfs((struct statfs *)b);
#ifdef SYS_mknod
	case SYS_mknod:
#endif
	case SYS_mknodat:
		return -EPERM;
	default:
		*handled = 0;
		return -ENOSYS;
	}
}
