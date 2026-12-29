/*
 * The descriptor table: one per process, in the library. A descriptor names
 * an open description, which several descriptors share after dup. Numbering
 * is lowest-free, 0 stdin, 1 stdout, 2 stderr, the same rules Rust std and
 * Go follow on NONOS. Nothing is inherited by a spawned program.
 */
#ifndef NONOS_FD_H
#define NONOS_FD_H

#include <stdint.h>
#include <stddef.h>
#include "pipe_nonos.h"

#define NONOS_FD_MAX 1024
#define NONOS_PATH_MAX 255

enum nonos_kind {
	K_STDIN = 1,     /* MSRD */
	K_STDOUT,        /* MSOW */
	K_TTY,           /* /dev/tty: the Terminal, read as stdin, written as stdout */
	K_FILE,          /* a vfs_pool handle */
	K_DIR,           /* a directory, listed with OP_LIST */
	K_SOCKET,        /* a net.sockets handle */
	K_PIPE_R,        /* the read end of a pipe (pipe.c) */
	K_PIPE_W,        /* a pipe write end */
	K_NULL,          /* a memory device (/dev/null, /dev/zero ...), its 1:minor in handle */
	K_UNIX,          /* a Unix-domain socket in this process (unix.c) */
	K_TIMER,         /* a timerfd, counted in this process (timer.c) */
	K_EPOLL,         /* an epoll set, kept in this process (epoll.c) */
	K_EVENT,         /* an eventfd, counted in this process (eventfd.c) */
};

struct nonos_ofd {
	int refs;
	int kind;
	int flags;               /* O_ACCMODE | O_APPEND | O_NONBLOCK */
	uint32_t handle;
	/* K_FILE: held across every op that uses or moves the offset of the store, so
	 * pread/pwrite seek, transfer and seek back is one step to other
	 * threads. vfs_pool has no positioned READ/WRITE to make it unneeded.
	 * Lock order: while it is held the vfs_pool of only this description calls
	 * run, and the only locks taken under it are leaves held for a moment
	 those of * (malloc, and limits_lock for RLIMIT_FSIZE); no other descriptor
	 * pos_lock, table_lock or cwd_lock is taken. fd_close and ofd_release
	 * never take it (release
	 * runs once the last reference is gone, so no op can hold it then). */
	volatile int pos_lock[1];
	char path[NONOS_PATH_MAX + 1];
	/* K_DIR: the listing, read once at open */
	unsigned char *list;
	size_t list_len, list_pos;
	/* K_SOCKET */
	int sock_type;           /* SOCK_STREAM or SOCK_DGRAM */
	int sock_state;          /* bound, listening, connected bits: read and set atomically */
	volatile int state_lock[1];  /* held by each change of state; guards local_port, the peer */
	uint16_t local_port;
	unsigned char local_ip[4];   /* the address bound: 0.0.0.0 for any */
	unsigned char peer_ip[4];
	uint16_t peer_port;
	int shut_rd, shut_wr;
	long rcv_timeout_ms, snd_timeout_ms;   /* SO_RCVTIMEO, SO_SNDTIMEO; 0 = none */
	uint32_t recv_seq;        /* numbers RECVs: a retried call gets its answer replayed */
	/* Options net.sockets has no counterpart for, kept as set and given back
	 * (sock.c, recorded_opts): bit n of opts_set says recorded_opts[n] was set. */
	int opts_set;
	int opt_val[16];
	/* What a readiness check took off the service ahead of the caller, which
	 * the next recv or accept hands out first (sock.c, poll.c): received
	 * bytes (a whole datagram on UDP), or an accepted connection. */
	volatile int stash_lock[1];
	unsigned char *stash;
	size_t stash_len, stash_at;
	int stash_has;
	uint32_t stash_child;
	int stash_has_child;
	/* The thread whose poll has net.sockets watching this socket, 0 for
	 * none: the service rings one thread per socket, so a second poll on
	 * it at once asks as before instead (poll.c). */
	uint32_t watcher;
	/* K_FILE, K_DIR: the next in the list of what is open by path (fd.c,
	 * open_files), and for a file, whether an unlink took its name away
	 * while it was open: path is then the hidden name it was moved to,
	 * which the last close removes. path and unlinked are under files_lock. */
	struct nonos_ofd *next_file;
	int unlinked;
	/* K_PIPE_R, K_PIPE_W: the pipe both ends share. K_UNIX: the pipe it
	 * reads (pipe) and the one it writes (tx), the the other way of the peer. */
	struct nonos_pipe *pipe, *tx;
	/* K_TIMER, under the lock of timer.c: its clock, whether it is armed, when it
	 * is next due and its interval in nanoseconds of that clock, and the
	 * expirations not read yet. */
	int t_clock, t_armed;
	int64_t t_next, t_interval;
	uint64_t t_ticks;
	/* K_EVENT, under the lock of eventfd.c: the counter; ev_sem: EFD_SEMAPHORE. */
	uint64_t ev_count;
	int ev_sem;
};

/* The flags of the description are read on every transfer and changed by fcntl
 * and FIONBIO from any thread: read them with an acquire load and change
 * them in one compare-and-swap, so no update loses the bit of another. */
static inline int ofd_flags(const struct nonos_ofd *o)
{
	return __atomic_load_n(&o->flags, __ATOMIC_ACQUIRE);
}

static inline void ofd_flags_set(struct nonos_ofd *o, int clear, int set)
{
	int old = __atomic_load_n(&o->flags, __ATOMIC_RELAXED);
	while (!__atomic_compare_exchange_n(&o->flags, &old, (old & ~clear) | set, 0,
	                                    __ATOMIC_ACQ_REL, __ATOMIC_RELAXED))
		;
}

#define NONOS_DEV_NULL_MINOR 3   /* Linux 1:3 and 1:5 (fd.c devices) */
#define NONOS_DEV_ZERO_MINOR 5
static inline int __nonos_is_dev_null(const struct nonos_ofd *o)
{
	return o->kind == K_NULL && o->handle == NONOS_DEV_NULL_MINOR;
}

struct nonos_ofd *__nonos_fd_get(int fd);
int __nonos_fd_install(struct nonos_ofd *o, int min, int cloexec);
struct nonos_ofd *__nonos_ofd_new(int kind);
void __nonos_ofd_put(struct nonos_ofd *o);

/* Resolve a path against a directory descriptor (AT_FDCWD for the working
 * directory) into an absolute, lexically normalised path. 0 or -errno. */
int __nonos_resolve(int dirfd, const char *path, char out[NONOS_PATH_MAX + 1]);

/* A condition wait inside the calls of the library (a pipe, poll, a lock,
 * a timer): never a cancellation point of its own, so a cancelled thread
 * is never ended holding the locks of the library. The call it is in is the
 * cancellation point, at its entry, as musl makes it. until 0 waits without
 * a time limit. */
#include <pthread.h>
#include <time.h>
static inline int __nonos_cond_wait(pthread_cond_t *c, pthread_mutex_t *m, const struct timespec *until)
{
	int cs, r;
	pthread_setcancelstate(PTHREAD_CANCEL_DISABLE, &cs);
	r = until ? pthread_cond_timedwait(c, m, until) : pthread_cond_wait(c, m);
	pthread_setcancelstate(cs, 0);
	return r;
}

/* poll.c: something a poll may be waiting on changed in this process. */
void __nonos_ready_changed(void);

/* fd.c and statx.c: stat of a path or, with AT_EMPTY_PATH, a descriptor. */
struct kstat; struct statx;
long __nonos_fstatat(int dirfd, const char *path, struct kstat *k, int flags);
long __nonos_statx(int dirfd, const char *path, int flags, unsigned mask, struct statx *out);

long __nonos_file_syscall(long n, long a, long b, long c, long d, long e, long f, int *handled);
long __nonos_sock_syscall(long n, long a, long b, long c, long d, long e, long f, int *handled);
long __nonos_poll_syscall(long n, long a, long b, long c, long d, long e, long f, int *handled);
long __nonos_timer_syscall(long n, long a, long b, long c, long d, long e, long f, int *handled);
long __nonos_epoll_syscall(long n, long a, long b, long c, long d, long e, long f, int *handled);
long __nonos_event_syscall(long n, long a, long b, long c, long d, long e, long f, int *handled);
long __nonos_hint_syscall(long n, long a, long b, long c, long d, long e, long f, int *handled);
long __nonos_vec_syscall(long n, long a, long b, long c, long d, long e, long f, int *handled);
long __nonos_mem_syscall(long n, long a, long b, long c, long d, long e, long f, int *handled);
struct sysinfo; long __nonos_sysinfo(struct sysinfo *si);

/* timer.c: for read and poll. */
long __nonos_timer_read(struct nonos_ofd *o, void *buf, size_t len);
long __nonos_timer_due(struct nonos_ofd *o);

/* sock.c, unix.c, fd.c and console.c: the transfers of a socket and of
 * stdout, and the readiness of a socket and of the console. */
long __nonos_sock_recv(struct nonos_ofd *o, void *buf, size_t len, int flags);
long __nonos_sock_send(struct nonos_ofd *o, const void *buf, size_t len, int flags);
long __nonos_unix_recv(struct nonos_ofd *o, void *buf, size_t len, int flags, size_t *whole);
long __nonos_unix_send(struct nonos_ofd *o, const void *buf, size_t len, int flags);
int __nonos_sock_ready(struct nonos_ofd *o);
int __nonos_console_ready(void);
long __nonos_console_write(const void *buf, size_t len, int nonblock);

/* eventfd.c: for read, write and poll. */
long __nonos_event_read(struct nonos_ofd *o, void *buf, size_t len);
long __nonos_event_write(struct nonos_ofd *o, const void *buf, size_t len);
int __nonos_event_ready(struct nonos_ofd *o);

#endif
