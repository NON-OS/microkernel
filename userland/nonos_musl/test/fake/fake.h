/*
 * A fake kernel and fake vfs_pool and net.sockets services, in-process, for
 * testing the C library file and socket layers on a host. The services
 * speak the frames of abi/services.toml. A test can make either one lie: a
 * status that is no errno, a count past what was sent, a body larger than
 * was asked for, a listing of its choosing.
 */
#ifndef FAKE_H
#define FAKE_H
#include <stddef.h>
#include <stdint.h>

/* What the C library under test exposes (fd.c, sock.c). */
long __nonos_file_syscall(long n, long a, long b, long c, long d, long e, long f, int *handled);
long __nonos_sock_syscall(long n, long a, long b, long c, long d, long e, long f, int *handled);
long __nonos_poll_syscall(long n, long a, long b, long c, long d, long e, long f, int *handled);
long __nonos_timer_syscall(long n, long a, long b, long c, long d, long e, long f, int *handled);

/* The calls a test makes, through the layer under test. */
long fs(long n, long a, long b, long c, long d);
long sk(long n, long a, long b, long c, long d, long e, long f);

/* Lies. Each applies to the next reply to its op, then clears, unless
 * sticky is set. 0 leaves the reply honest. */
struct fake_lie {
	int op;                  /* the vfs or sockets op to lie on */
	int sockets;             /* 1: a net.sockets op, 0: a vfs_pool op */
	int sticky;
	int32_t status;          /* a vfs status word, or a sockets status code */
	int set_status;
	int32_t count_delta;     /* WRITE: add this to the written count */
	size_t body_len;         /* a body of this many bytes ... */
	const unsigned char *body;   /* ... with these bytes (zero if null) */
	int set_body;
};
void fake_lie(struct fake_lie l);
void fake_reset(void);

/* A directory in the store. */
void fake_dir(const char *path);
int fake_count(const char *needle);

/* A store path whose LIST reply is exactly this body. */
void fake_listing(const char *prefix, const unsigned char *body, size_t len);

/* Stored names LIST answers from, as vfs serves a rooted process (fake_list.c). */
extern const char *const *fake_names; extern size_t fake_nnames;
extern long fake_list_calls;
extern int fake_list_no_pages, fake_list_stuck;   /* no CHILDREN; CHILDREN but no after */
long fake_list_names(const unsigned char *a, size_t alen, unsigned char *body, size_t *blen);
extern const char *fake_stat_root; int fake_stat_refused(const char *path); uint64_t fake_mount_ino(const char *path);   /* fake_stat_root.c, fake_ino.c */

/* Arguments the kernel hands the next program, NUL-separated, with no NUL
 * after the last (as src/syscall/microkernel/process/args.rs builds them),
 * and how much they grow between the size query and the copy. */
void fake_args(const unsigned char *blob, size_t len, size_t grow);

/* Whom the handles of the vfs_pool belong to. Under both rules a request payload
 * pid must be the sending thread. FAKE_BY_THREAD (the default) is the
 * rule at 551bbd3470: a handle belongs to the thread that opened it.
 * FAKE_BY_PROCESS is vfs/handles-per-process (not yet
 * merged): the service maps the sending thread to its process, and
 * a handle belongs to the process, path requests and CLOSE included. */
enum { FAKE_BY_THREAD = 0, FAKE_BY_PROCESS = 1 };
extern int fake_identity;

/* A console: tty says which of fd 0, 1 and 2 the kernel reports on a
 * terminal (bit n for fd n, MkTtyQuery); stdin reads are given input, a piece
 * a read (NUL-separated, len counts all). Stdout goes to fake_stdout, but the
 * next fake_con_full writes are EAGAIN (a full route Pipe), or all EPIPE when
 * it is below 0. With no console, stdin is closed and stdout writes fail. */
void fake_console(int tty, const char *input, size_t len);
extern char fake_stdout[4096];
extern size_t fake_stdout_len;
extern int fake_con_full;
/* The next fake_con_empty stdin reads find nothing waiting (0), as before
 * anything is typed. */
extern int fake_con_empty;
/* The next fake_accept_empty ACCEPTs find no connection waiting
 * (NO_TRANSPORT); after them ACCEPT hands out fake_accept_child, when set. */
extern int fake_accept_empty;
extern uint32_t fake_accept_child;
/* The next fake_recv_empty RECVs find nothing (NO_TRANSPORT); after them RECV
 * answers fake_recv_body, when set. */
extern int fake_recv_empty;
extern const char *fake_recv_body;
/* When not 0, MkIpcRecvFrom answers this at once: a thread with no inbox. */
extern int fake_recv_from_refused;
/* MK_YIELD traps, and the __nonos_sleep_ms calls with the ms they asked
 * for in all: what a caller does while it waits. */
extern int fake_yields, fake_sleeps;
extern unsigned long fake_slept_ms;

/* The child MkProcSpawn starts. The test sets what it will write
 * (output, NUL-separated pieces, one per MkProcOutput), whether it is
 * still alive and its exit code; the fake records the request, the start
 * blob, and what the parent fed its stdin. spawn_cap says whether the
 * caller holds ProcessSpawn (MkCapCheck). */
struct fake_child {
	int spawned;
	uint32_t pid;
	uint32_t lens[4];            /* elf, cert, manifest, trailer */
	unsigned char args[4096];
	size_t args_len;
	unsigned char stdin_got[8192];
	size_t stdin_len;
	int stdin_closed;
	int stdin_nomem;             /* 1: MkProcInput finds the kernel heap too low (ENOMEM) */
	const char *output;
	size_t out_len, out_at;
	int alive, exit_code;
	int called_without_cap;      /* MkProcSpawn without ProcessSpawn: the capsule would be ended */
	uint32_t routes;             /* the reserved word a spawn was made with */
};
extern struct fake_child fake_child;
extern int fake_spawn_cap;
/* 1: the kernel takes the stdio routes of MkProcSpawn (process::stdio_route,
 * stdout in bits 0-1, stdin in 4-5); 0: one older than them, which refuses
 * any reserved bit (EINVAL). */
extern int fake_spawn_routes;
/* 1: the RENAME of the store replaces a taken name in one step, as rename(2)
 * does; 0: it refuses one (EEXIST), as at 551bbd3470. fake_renames counts
 * RENAMEs served. */
extern int fake_store_replaces;
/* The largest file of the store, as MAX_FILE_BYTES; 0 for none. run.sh builds the
 * library with VFS_MAX_FILE at 1 MiB, the size the tests set here. */
extern unsigned long fake_max_file;
extern long fake_renames, fake_unlinks;

/* net.sockets' readiness push, WATCH 15, UNWATCH 16 and ARM 17 (branch
 * net-sockets-readiness-serve, watch/table.rs).
 * fake_watch 0 is the service at 551bbd3470, which answers them as ops it
 * lacks (BAD_OP); 1 serves them. fake_sock_level sets a socket level
 * (1 readable, 2 writable, 4 hung up, 8 failed) from any thread, as the
 * transports under it would, and rings the thread watching it; POLL then
 * answers the level too. SOCKET hands out handles 1, 2, 3 ... from a reset.
 * The kernel side: every thread has an inbox, MkIpcSendToPid writes to it
 * (EPERM when fake_wake_refused; fake_wakes_sent counts those it wrote)
 * and MkIpcRecvFrom on endpoint 0 reads it,
 * and a service call loses whatever sits in the inbox of the caller, as a
 * thread waiting on the reply of a call drops every uncorrelated message.
 * fake_watch_cap bounds the watch table of the service (0: 64). */
extern int fake_watch, fake_wake_refused, fake_watch_cap;
void fake_sock_level(uint32_t handle, unsigned bits);
extern long fake_doorbells, fake_dropped, fake_arms, fake_watch_calls, fake_inbox_waits, fake_wakes_sent;
/* MK_PID_ALIVE answers 1 for this process threads too (sys_tests). */
extern int fake_threads_alive;
#include "fake_futex.h"
/* When the at_watch-th WATCH (1 for the first) is served, socket handle
 * level becomes bits within that call: its doorbell lands while the caller
 * waits on the reply, and is lost. */
struct fake_rise { long at_watch; uint32_t handle; unsigned bits; };
extern struct fake_rise fake_rise;

/* Where CONNECT points each socket (by handle), and where the last SEND
 * went and how long it was: the UDP service sends a datagram only to where
 * the socket points. */
struct fake_dest { unsigned char ip[4]; uint16_t port; };
extern struct fake_dest fake_sk_dest[128], fake_last_send_dest;
extern long fake_sends, fake_last_send_len;
/* The last connect by name: its op (12 or 20, 0 for none since the reset)
 * and the name it carried. */
extern int fake_host_op;
/* The address the last BIND carried. */
extern unsigned char fake_last_bind_ip[4];
extern char fake_host_name[256];

/* How many times each call reached a fake service. */
extern long fake_calls;
/* MkThreadRedirect calls the library made: sets of the handler, marks,
 * and the last thread marked. */
extern long fake_redirect_sets, fake_redirect_marks, fake_redirect_tid;
/* MK_EXIT: the threads that ended and the code of the last. */
extern long fake_exits, fake_exit_code;
/* MkProcStat: 1 the fixed numbers of fake.c, 2 the rows of fake_ppid.c. */
extern int fake_procstat_on; long fake_procstat_rows(uint64_t *h, long max);

#endif
