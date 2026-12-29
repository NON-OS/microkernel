/*
 * The fake kernel and services behind fake.h. The vfs keeps real files in
 * memory, with an offset per handle, so a read sees what a write put there;
 * it yields inside each call, the way a real IPC round trip gives other
 * threads their turn, so a missing lock in the library shows as a race.
 */
#include <errno.h>
#include <pthread.h>
#include <sched.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>
#include <limits.h>
#include <unistd.h>
#include <sys/resource.h>
#include <sys/syscall.h>
#include "fake.h"
#include "fake_mem.h"
#include "fake_root.h"
#include "fake_links.h"

#define VFS_MAGIC 0x4E4F5646u
#define SK_MAGIC 0x4E534B54u
#define PORT_VFS 7
#define PORT_SK 8

/* Weak, the definition of so sys.c stands where sys_tests links it. */
__attribute__((weak)) uint32_t __nonos_pid = 100;
volatile int *__nonos_clear_tid __attribute__((weak));
char __nonos_start_cwd[256] __attribute__((weak));
long fake_calls;

static pthread_mutex_t m = PTHREAD_MUTEX_INITIALIZER;

/* The first thread to make a call is the main thread of the program. */
static pthread_t main_thread;
static pthread_once_t main_once = PTHREAD_ONCE_INIT;
static void note_main(void) { main_thread = pthread_self(); }
static int pthread_main_np_fake(void)
{
	pthread_once(&main_once, note_main);
	return pthread_equal(main_thread, pthread_self());
}

/* ---------------------------------------------------------------- lies */

static struct fake_lie lies[8];
static int nlies;

void fake_lie(struct fake_lie l)
{
	pthread_mutex_lock(&m);
	if (nlies < 8) lies[nlies++] = l;
	pthread_mutex_unlock(&m);
}

static int take_lie(int sockets, int op, struct fake_lie *out)
{
	for (int i = 0; i < nlies; i++) {
		if (lies[i].sockets != sockets || lies[i].op != op) continue;
		*out = lies[i];
		if (!lies[i].sticky) lies[i] = lies[--nlies];
		return 1;
	}
	return 0;
}

/* ---------------------------------------------------------------- files */

struct file { char path[256]; unsigned char *data; size_t len; int dir; unsigned mode;
	int timed, with_mode; uint64_t mtime, atime; };   /* timed: SETTIMES has set them */
struct handle { int used; int file; uint64_t pos; uint32_t owner; };
static struct file files[64];
static int nfiles;
static struct handle handles[64];
static char list_prefix[256];
static unsigned char list_body[4096];
static size_t list_len = (size_t)-1;

void fake_listing(const char *prefix, const unsigned char *body, size_t len)
{
	strcpy(list_prefix, prefix);
	memcpy(list_body, body, len);
	list_len = len;
}

static void sk_reset(void);

void fake_reset(void)
{
	fake_exits = fake_exit_code = 0;
	pthread_mutex_lock(&m);
	for (int i = 0; i < nfiles; i++) free(files[i].data);
	memset(files, 0, sizeof files);
	memset(handles, 0, sizeof handles);
	nfiles = 0;
	nlies = 0;
	fake_identity = FAKE_BY_THREAD;
	fake_procstat_on = 0;
	list_len = (size_t)-1;
	memset(&fake_child, 0, sizeof fake_child);
	fake_names = 0, fake_nnames = 0;
	fake_stat_root = 0;
	fake_list_calls = fake_list_no_pages = fake_list_stuck = 0;
	fake_spawn_cap = fake_spawn_routes = fake_store_replaces = 0;
	fake_max_file = 0;
	fake_renames = fake_unlinks = 0;
	sk_reset();
	pthread_mutex_unlock(&m);
}

/* How many stored paths contain `needle`. */
int fake_count(const char *needle)
{
	int n = 0;
	pthread_mutex_lock(&m);
	for (int i = 0; i < nfiles; i++) if (files[i].path[0] && strstr(files[i].path, needle)) n++;
	pthread_mutex_unlock(&m);
	return n;
}

void fake_dir(const char *path)
{
	pthread_mutex_lock(&m);
	strcpy(files[nfiles].path, path);
	files[nfiles++].dir = 1;
	pthread_mutex_unlock(&m);
}

static int find(const char *p)
{
	for (int i = 0; i < nfiles; i++) if (!strcmp(files[i].path, p)) return i;
	return -1;
}

static void getpath(const unsigned char *b, char *out)
{
	memcpy(out, b + 1, b[0]);
	out[b[0]] = 0;
}

static void put32(unsigned char *p, uint32_t v) { memcpy(p, &v, 4); }
static void put64(unsigned char *p, uint64_t v) { memcpy(p, &v, 8); }
static uint32_t get32(const unsigned char *p) { uint32_t v; memcpy(&v, p, 4); return v; }

/* Answers one vfs request: returns the status, writes the body. */
/* Who sent the call. Each thread has its own id, as on NONOS, the main
 * thread being the process (__nonos_pid). fake_identity says how the
 * service names a caller: by thread, as the resolve_caller of the vfs_pool does at
 * 551bbd3470, or by process, as a kernel sender-tgid stamp or MTGR in the
 * service would: fake.h. */
long fake_exits, fake_exit_code;
int fake_identity;
static __thread uint32_t my_tid;
static uint32_t next_tid = 101;

static uint32_t tid(void)
{
	if (!my_tid) my_tid = pthread_main_np_fake() ? __nonos_pid : __atomic_fetch_add(&next_tid, 1, __ATOMIC_SEQ_CST);
	return my_tid;
}

/* Who owns what a caller opens: the sending thread, or its process. */
static uint32_t caller(void) { return fake_identity == FAKE_BY_PROCESS ? __nonos_pid : tid(); }

/* The payload pid stands for the caller only when it is the sending
 * thread, as split_caller insists (EACCES otherwise), under either
 * rule: the per-process service maps that thread to its process, it does
 * not take a process id from the payload. */
static int32_t check_caller(const unsigned char *pl)
{
	return get32(pl) == tid() ? 0 : -13;
}

static int owns(int h) { return h >= 1 && h <= 64 && handles[h - 1].used && handles[h - 1].owner == caller(); }

static int32_t vfs(uint16_t op, const unsigned char *pl, size_t plen, unsigned char *body, size_t *blen)
{
	char path[256];
	const unsigned char *a = pl + 4;   /* past the pid */
	*blen = 0;
	int32_t who = check_caller(pl);
	if (who) return who;
	/* A handle belongs to whoever opened it. */
	if ((op == 2 || op == 3 || op == 4 || op == 16) && !owns(get32(a))) return -9;
	switch (op) {
	case 1: { /* OPEN path, flags */
		getpath(a, path);
		uint32_t fl = get32(a + 1 + a[0]);
		int f = find(path);
		if (f < 0) {
			if (!(fl & 1)) return -2;
			f = nfiles++;
			strcpy(files[f].path, path);
			files[f].mode = 0644;
		}
		/* store/fdtable/open.rs: truncating needs the owner-write bit;
		 * otherwise the handle opens and only a write is refused. */
		if ((fl & 2) && files[f].mode && !(files[f].mode & 0200)) return -13;
		if (fl & 2) files[f].len = 0;
		for (int h = 0; h < 64; h++) if (!handles[h].used) {
			handles[h] = (struct handle){ 1, f, 0, caller() };
			put32(body, h + 1); *blen = 4; return 0;
		}
		return -24;
	}
	case 2: handles[get32(a) - 1].used = 0; return 0;
	case 3: { /* READ handle, want */
		struct handle *h = &handles[get32(a) - 1];
		struct file *f = &files[h->file];
		size_t want = get32(a + 4);
		size_t n = h->pos >= f->len ? 0 : f->len - h->pos;
		if (n > want) n = want;
		if (n) memcpy(body, f->data + h->pos, n);
		h->pos += n; *blen = n; return 0;
	}
	case 4: { /* WRITE handle, bytes: a handle without the write bit is refused */
		if (files[handles[get32(a) - 1].file].mode && !(files[handles[get32(a) - 1].file].mode & 0200)) return -13;
		struct handle *h = &handles[get32(a) - 1];
		struct file *f = &files[h->file];
		size_t n = plen - 8;
		uint64_t pos = h->pos;
		sched_yield();                 /* the turn of the store: others run */
		/* store/fdtable/write.rs: past the largest file, refused whole as Full. */
		if (fake_max_file && pos + n > fake_max_file) return -28;
		if (pos + n > f->len) {
			f->data = realloc(f->data, pos + n);
			memset(f->data + f->len, 0, pos > f->len ? pos - f->len : 0);
			f->len = pos + n;
		}
		memcpy(f->data + pos, a + 4, n);
		h->pos = pos + n;
		put32(body, n); *blen = 4; return 0;
	}
	case 5: { /* STAT path */
		getpath(a, path);
		int f = fake_stat_refused(path) ? -13 : find(path);   /* fake_stat_root.c */
		if (f < 0) return f == -13 ? f : -2;
		put64(body, files[f].len);
		put32(body + 8, files[f].dir | (!files[f].mode || files[f].mode & 0200 ? 2 : 0));
		put64(body + 12, files[f].mtime);
		if (files[f].with_mode || fake_mount_ino(path)) {   /* fake_ino.c */
			put64(body + 20, files[f].atime);
			put64(body + 28, 0);
			put64(body + 36, fake_mount_ino(path));
			put32(body + 44, files[f].mode);
			*blen = files[f].with_mode ? 48 : 44;   /* no mode: the default bits */
			return 0;
		}
		/* Modified, then accessed, once SETTIMES has kept them; before,
		 * the 20 bytes of a store that keeps no access time. */
		if (files[f].timed) { put64(body + 20, files[f].atime); *blen = 28; return 0; }
		*blen = 20; return 0;
	}
	case 6: /* LIST prefix */
		getpath(a, path);
		if (list_len != (size_t)-1 && !strcmp(path, list_prefix)) {
			memcpy(body, list_body, list_len); *blen = list_len; return 0;
		}
		if (fake_names) return fake_list_names(a, plen - 4, body, blen);   /* fake_list.c */
		{
			/* The files themselves, by full name, as the store lists. */
			size_t at = 0, pl = strlen(path);
			for (int i = 0; i < nfiles; i++) {
				size_t l = strlen(files[i].path);
				if (!l || files[i].dir || strncmp(files[i].path, path, pl)) continue;
				body[at] = l;
				memcpy(body + at + 1, files[i].path, l);
				at += 1 + l;
			}
			*blen = at;
		}
		return 0;
	case 9: { /* UNLINK path: as the store does, every handle on it closes */
		fake_unlinks++;
		getpath(a, path);
		int f = find(path);
		if (f < 0) return -2;
		if (files[f].dir) return -21;
		for (int h = 0; h < 64; h++) if (handles[h].used && handles[h].file == f) handles[h].used = 0;
		free(files[f].data);
		files[f] = (struct file){ { 0 }, 0, 0, 0 };
		return 0;
	}
	case 11: { /* RMDIR path, recursive: the store refuses one with anything under it */
		getpath(a, path);
		int f = find(path);
		if (f < 0) return -2;
		if (!files[f].dir) return -20;
		size_t pl = strlen(path);
		for (int i = 0; i < nfiles; i++)
			if (files[i].path[0] && !strncmp(files[i].path, path, pl) && files[i].path[pl] == '/') return -39;
		files[f] = (struct file){ { 0 }, 0, 0, 0 };
		return 0;
	}
	case 10: { /* RENAME old, new: the store at 551bbd3470 refuses a new name
	            * in use; with fake_store_replaces it replaces one as rename(2)
	            * does (store/fdtable/rename.rs), closing the replaced file
	            * handles and wiping it. */
		char to[256];
		getpath(a, path);
		getpath(a + 1 + a[0], to);
		int f = find(path);
		if (f < 0) return -2;
		int t = find(to);
		fake_renames++;
		if (t >= 0 && !fake_store_replaces) return -17;
		if (t >= 0) {
			size_t tl = strlen(to);
			if (files[f].dir && !files[t].dir) return -20;
			if (!files[f].dir && files[t].dir) return -21;
			for (int i = 0; i < nfiles; i++)
				if (files[i].path[0] && !strncmp(files[i].path, to, tl) && files[i].path[tl] == '/') return -39;
			for (int h = 0; h < 64; h++) if (handles[h].used && handles[h].file == t) handles[h].used = 0;
			free(files[t].data);
			files[t] = (struct file){ { 0 }, 0, 0, 0 };
		}
		size_t pl = strlen(path);
		for (int i = 0; i < nfiles; i++)
			if (!strncmp(files[i].path, path, pl) && files[i].path[pl] == '/') {
				char moved[256];
				snprintf(moved, sizeof moved, "%s%s", to, files[i].path + pl);
				strcpy(files[i].path, moved);
			}
		strcpy(files[f].path, to);
		return 0;
	}
	case 15: { /* CHMOD path, mode u16: the store keeps the low nine bits */
		getpath(a, path);
		int f = find(path);
		if (f < 0) return -2;
		uint16_t mode; memcpy(&mode, a + 1 + a[0], 2);
		files[f].mode = mode & 0777;
		files[f].with_mode = 1;
		return 0;
	}
	case 13: { /* TRUNCATE path, size */
		getpath(a, path);
		int f = find(path);
		if (f < 0) return -2;
		uint64_t size; memcpy(&size, a + 1 + a[0], 8);
		if (size > files[f].len) {
			unsigned char *d = realloc(files[f].data, size);
			if (!d) return -12;
			memset(d + files[f].len, 0, size - files[f].len);
			files[f].data = d;
		}
		files[f].len = size;
		return 0;
	}
	case 14: { /* USAGE: files, bytes held, the name ceiling, then the byte
		    * budget and what of it is free (capsule_vfs handlers/usage.rs) */
		uint64_t held = 0, budget = 16 << 20;
		int n = 0;
		for (int i = 0; i < nfiles; i++) if (files[i].path[0]) { n++; held += files[i].len; }
		put32(body, n); put64(body + 4, held); put32(body + 12, 64);
		put64(body + 16, budget); put64(body + 24, held < budget ? budget - held : 0);
		*blen = 32; return 0;
	}
	case 27: { /* SETTIMES path, accessed, modified: each word all ones is
		    * left as it is (capsule_vfs handlers/settimes.rs) */
		getpath(a, path);
		int f = find(path);
		if (f < 0) return -2;
		uint64_t w[2];
		memcpy(w, a + 1 + a[0], 16);
		if (w[0] != UINT64_MAX) files[f].atime = w[0];
		if (w[1] != UINT64_MAX) files[f].mtime = w[1];
		files[f].timed = 1;
		return 0;
	}
	case 16: { /* SEEK handle, whence, offset */
		struct handle *h = &handles[get32(a) - 1];
		int64_t off; memcpy(&off, a + 5, 8);
		uint64_t base = a[4] == 0 ? 0 : a[4] == 1 ? h->pos : files[h->file].len;
		sched_yield();
		h->pos = base + off;
		put64(body, h->pos); *blen = 8; return 0;
	}
	default: return 0;
	}
}

/* ---------------------------------------------------------------- sockets */

int fake_watch, fake_wake_refused, fake_watch_cap;
struct fake_dest fake_sk_dest[128], fake_last_send_dest;
unsigned char fake_last_bind_ip[4];
int fake_host_op;
char fake_host_name[256];
long fake_sends, fake_last_send_len;
struct fake_rise fake_rise;
int fake_threads_alive;
long fake_doorbells, fake_dropped, fake_arms, fake_watch_calls, fake_inbox_waits, fake_futex_waits, fake_wakes_sent;
static uint32_t next_handle;
static unsigned sk_level[128];

/* The kernel per-thread inboxes, under inbox_m (taken after m). */
#define INBOX_MSGS 8
struct inbox { uint32_t tid; int n; size_t len[INBOX_MSGS]; uint32_t from[INBOX_MSGS]; unsigned char msg[INBOX_MSGS][4200]; };
static struct inbox inboxes[32];
static pthread_mutex_t inbox_m = PTHREAD_MUTEX_INITIALIZER;
static pthread_cond_t inbox_c = PTHREAD_COND_INITIALIZER;

static struct inbox *inbox_of(uint32_t t)
{
	for (int i = 0; i < 32; i++) if (inboxes[i].tid == t) return &inboxes[i];
	for (int i = 0; i < 32; i++) if (!inboxes[i].tid) { inboxes[i].tid = t; return &inboxes[i]; }
	return 0;
}

static long inbox_put(uint32_t to, uint32_t from, const void *msg, size_t len)
{
	pthread_mutex_lock(&inbox_m);
	struct inbox *b = inbox_of(to);
	long r = -EBUSY;
	if (b && b->n < INBOX_MSGS && len <= sizeof b->msg[0]) {
		memcpy(b->msg[b->n], msg, len);
		b->len[b->n] = len;
		b->from[b->n++] = from;
		pthread_cond_broadcast(&inbox_c);
		r = 0;
	}
	pthread_mutex_unlock(&inbox_m);
	return r;
}

/* The watch table, as watch/table.rs keeps it. */
struct watch { int used; uint32_t h; uint64_t token; uint32_t waiter; unsigned interest, armed, pending, inflight; int hup_told; };
struct waiter { uint32_t tid; int out; uint64_t seq; };
static struct watch watches[64];
static struct waiter waiters[32];
static uint64_t bell_seq;

static struct watch *watch_of(uint32_t h)
{
	for (int i = 0; i < 64; i++) if (watches[i].used && watches[i].h == h) return &watches[i];
	return 0;
}

static struct waiter *waiter_of(uint32_t t, int make)
{
	for (int i = 0; i < 32; i++) if (waiters[i].tid == t) return &waiters[i];
	if (make) for (int i = 0; i < 32; i++) if (!waiters[i].tid) { waiters[i] = (struct waiter){ t, 0, 0 }; return &waiters[i]; }
	return 0;
}

/* A thread of this process: the main one, or one the fake numbered. */
static int our_thread(uint32_t t)
{
	return t == __nonos_pid || (t >= 101 && t < __atomic_load_n(&next_tid, __ATOMIC_SEQ_CST));
}

/* Entries for t pending bits into out (a doorbell keeps them in flight
 * until its ARM; a reply hands them over): the length written. */
static size_t bell(uint32_t t, uint64_t seq, int keep, unsigned char *out)
{
	uint16_t count = 0, ver = 1;
	uint32_t port = 4460;
	memcpy(out, "NRDY", 4);
	memcpy(out + 4, &ver, 2);
	memcpy(out + 6, &port, 4);
	memcpy(out + 10, &seq, 8);
	for (int i = 0; i < 64; i++) {
		struct watch *w = &watches[i];
		if (!w->used || w->waiter != t || !w->pending) continue;
		unsigned char *e = out + 22 + count * 12;
		memcpy(e, &w->token, 8);
		put32(e + 8, w->pending);
		if (keep) w->inflight |= w->pending;
		w->pending = 0;
		count++;
	}
	memcpy(out + 18, &count, 2);
	out[20] = out[21] = 0;
	return 22 + count * 12;
}

/* Under m: ring t if it is due one (observe, then harvest). */
static void ring(uint32_t t)
{
	struct waiter *x = waiter_of(t, 0);
	if (!x || x->out) return;
	int any = 0;
	for (int i = 0; i < 64; i++) any |= watches[i].used && watches[i].waiter == t && watches[i].pending;
	if (!any) return;
	unsigned char msg[22 + 64 * 12];
	uint64_t seq = ++bell_seq;
	size_t len = bell(t, seq, 1, msg);
	x->out = 1;
	x->seq = seq;
	if (inbox_put(t, 50, msg, len) == 0) fake_doorbells++;
}

static void observe(uint32_t h)
{
	struct watch *w = watch_of(h);
	if (!w) return;
	unsigned level = sk_level[h & 127], fire = w->armed & level;
	if ((level & 12) && !w->hup_told) { fire |= level & 12; w->hup_told = 1; }
	if (!fire) return;
	w->armed &= ~fire;
	w->pending |= fire;
	ring(w->waiter);
}

void fake_sock_level(uint32_t h, unsigned bits)
{
	pthread_mutex_lock(&m);
	sk_level[h & 127] = bits;
	observe(h);
	pthread_mutex_unlock(&m);
}

/* Under m. */
static void sk_reset(void)
{
	fake_watch = fake_wake_refused = fake_watch_cap = 0;
	fake_doorbells = fake_dropped = fake_arms = fake_watch_calls = fake_inbox_waits = fake_futex_waits = 0;
	fake_wakes_sent = 0;
	next_handle = 0;
	bell_seq = 0;
	memset(&fake_rise, 0, sizeof fake_rise);
	memset(fake_sk_dest, 0, sizeof fake_sk_dest);
	memset(&fake_last_send_dest, 0, sizeof fake_last_send_dest);
	fake_sends = fake_last_send_len = 0;
	fake_host_op = 0;
	memset(fake_host_name, 0, sizeof fake_host_name);
	memset(sk_level, 0, sizeof sk_level);
	memset(watches, 0, sizeof watches);
	memset(waiters, 0, sizeof waiters);
	pthread_mutex_lock(&inbox_m);
	memset(inboxes, 0, sizeof inboxes);
	pthread_mutex_unlock(&inbox_m);
}

int fake_accept_empty, fake_recv_empty, fake_recv_from_refused;
const char *fake_recv_body;
uint32_t fake_accept_child;

static uint16_t sockets(uint16_t op, const unsigned char *pl, size_t plen, unsigned char *body, size_t *blen)
{
	*blen = 0;
	uint32_t h = plen >= 4 ? get32(pl) : 0;
	if (op == 15) fake_watch_calls++;
	if (op >= 15 && op <= 17 && !fake_watch) return 3;   /* BAD_OP: the service at 551bbd3470 */
	switch (op) {
	case 2:                                        /* SOCKET */
		put32(body, ++next_handle);
		sk_level[next_handle & 127] = 0;
		*blen = 4;
		return 0;
	case 3:                                        /* BIND handle, ip, port */
		if (plen >= 8) memcpy(fake_last_bind_ip, pl + 4, 4);
		return 0;
	case 14:                                       /* CONNECT_NB: in progress, as net.sockets */
		return 0;                                  /* answers it, loopback or not */
	case 12: case 20: {                            /* CONNECT_HOST(_NB) handle, port, len, name */
		uint16_t l = 0;
		if (plen >= 8) memcpy(&l, pl + 6, 2);
		if (l == 0 || l > 253 || 8 + (size_t)l > plen) return 4;   /* BAD_LEN */
		fake_host_op = op;
		memcpy(fake_host_name, pl + 8, l);
		fake_host_name[l] = 0;
		return 0;
	}
	case 6:                                        /* CONNECT handle, ip, port */
		if (plen >= 10 && pl[4] == 127) return 14; /* net.ip refuses loopback: BAD_ADDR */
		if (plen >= 10) {
			memcpy(fake_sk_dest[h & 127].ip, pl + 4, 4);
			memcpy(&fake_sk_dest[h & 127].port, pl + 8, 2);
		}
		return 0;
	case 7:                                        /* SEND handle, bytes */
		fake_sends++;
		fake_last_send_dest = fake_sk_dest[h & 127];
		fake_last_send_len = plen - 4;
		return 0;
	case 8:                                        /* RECV: nothing yet (NO_TRANSPORT) */
		if (watch_of(h)) watch_of(h)->armed |= 1 & watch_of(h)->interest;   /* the E_AGAIN rule */
		if (fake_recv_empty) return fake_recv_empty--, 6;
		if (!fake_recv_body) return 6;
		*blen = strlen(fake_recv_body);
		memcpy(body, fake_recv_body, *blen);
		return 0;
	case 5:                                        /* ACCEPT: none waiting (NO_TRANSPORT) */
		if (fake_accept_empty) return fake_accept_empty--, 6;
		if (!fake_accept_child) return 0;
		put32(body, fake_accept_child);
		*blen = 4;
		return 0;
	case 9: {                                      /* CLOSE ends its watch */
		struct watch *w = watch_of(h);
		if (w) w->used = 0;
		return 0;
	}
	case 13:                                       /* POLL */
		if (!fake_watch) return 6;   /* net.tcp serves no op 10, so net.sockets fails it */
		body[0] = sk_level[h & 127] & 3;
		if (sk_level[h & 127] & 4) body[0] |= 4;
		*blen = 1;
		return 0;
	case 15: {                                     /* WATCH */
		if (plen < 20 || pl[5] || pl[6] || pl[7]) return 4;
		unsigned interest = pl[4];
		uint32_t waiter = get32(pl + 16);
		if (!(interest & 3) || (interest & ~3u)) return 4;
		if (!h || h > next_handle) return 5;
		if (!our_thread(waiter)) return 17;
		struct watch *w = watch_of(h);
		int cap = fake_watch_cap ? fake_watch_cap : 64, used = 0;
		for (int i = 0; i < 64; i++) used += watches[i].used;
		if (!w) {
			if (used >= cap) return 7;
			for (int i = 0; i < 64 && !w; i++) if (!watches[i].used) w = &watches[i];
		}
		if (!waiter_of(waiter, 1)) return 7;
		unsigned level = sk_level[h & 127];
		*w = (struct watch){ 1, h, 0, waiter, interest, interest & ~level, 0, 0, (level & 12) != 0 };
		memcpy(&w->token, pl + 8, 8);
		body[0] = level;
		*blen = 1;
		if (fake_rise.at_watch && fake_watch_calls == fake_rise.at_watch) {
			sk_level[fake_rise.handle & 127] = fake_rise.bits;
			observe(fake_rise.handle);
		}
		return 0;
	}
	case 16: {                                     /* UNWATCH */
		struct watch *w = watch_of(h);
		if (!h || h > next_handle) return 5;
		if (w) w->used = 0;
		return 0;
	}
	case 17: {                                     /* ARM, from the waiter itself */
		if (plen < 8) return 4;
		fake_arms++;
		uint64_t seq;
		memcpy(&seq, pl, 8);
		uint32_t t = tid();
		struct waiter *x = waiter_of(t, 0);
		if (x) {
			int acked = x->out && x->seq == seq;
			x->out = 0;
			for (int i = 0; i < 64; i++) {
				struct watch *w = &watches[i];
				if (!w->used || w->waiter != t) continue;
				if (!acked) w->pending |= w->inflight;
				w->inflight = 0;
			}
		}
		*blen = bell(t, 0, 0, body);
		return 0;
	}
	default: return 0;
	}
}

/* ---------------------------------------------------------------- the call */

int __nonos_service_port(const char *name, uint32_t *port)
{
	if (!strcmp(name, "vfs_pool")) { *port = PORT_VFS; return 0; }
	if (!strcmp(name, "net.sockets")) { *port = PORT_SK; return 0; }
	return -1;
}

long __nonos_ipc_call(uint32_t port, const void *txv, size_t tx_len, void *rxv, size_t rx_len,
                      unsigned long timeout_ms)
{
	const unsigned char *tx = txv;
	unsigned char *rx = rxv, body[70000];
	size_t blen;
	struct fake_lie l;
	(void)timeout_ms;
	pthread_mutex_lock(&m);
	fake_calls++;
	uint16_t op; memcpy(&op, tx + 6, 2);
	int sk = port == PORT_SK;
	int32_t st = sk ? sockets(op, tx + 20, tx_len - 20, body, &blen) : fake_links_call(tx, tx_len, body, &blen, vfs);
	if (take_lie(sk, op, &l)) {
		if (l.set_status) st = l.status;
		if (l.count_delta && blen == 4) put32(body, get32(body) + l.count_delta);
		if (l.set_body) {
			blen = l.body_len;
			if (l.body) memcpy(body, l.body, blen); else memset(body, 0, blen);
		}
	}
	pthread_mutex_unlock(&m);
	/* The caller waited on this reply: what sat in its inbox is lost. */
	pthread_mutex_lock(&inbox_m);
	struct inbox *ib = inbox_of(tid());
	if (ib && ib->n) { fake_dropped += ib->n; ib->n = 0; }
	pthread_mutex_unlock(&inbox_m);
	/* The reply frame, copied as MICL does: at most rx_len bytes, and the
	 * length of what was copied. */
	unsigned char out[70100];
	size_t hdr = sk ? 20 : 24, n = hdr + blen;
	memcpy(out, tx, 20);
	if (sk) { uint16_t s = st; memcpy(out + 8, &s, 2); memset(out + 10, 0, 2); }
	else memcpy(out + 20, &st, 4);
	uint32_t plen = blen + (sk ? 0 : 4);
	memcpy(out + 16, &plen, 4);
	memcpy(out + hdr, body, blen);
	if (n > rx_len) n = rx_len;
	memcpy(rx, out, n);
	return n;
}

/* ---------------------------------------------------------------- kernel */

static const unsigned char *args_blob;
static size_t args_len, args_grow;
static int args_asked;

void fake_args(const unsigned char *blob, size_t len, size_t grow)
{
	args_blob = blob; args_len = len; args_grow = grow; args_asked = 0;
}

static pthread_mutex_t con_m = PTHREAD_MUTEX_INITIALIZER;
static int con_on, con_tty;
static char con_in[65536];
static size_t con_len, con_at;
char fake_stdout[4096];
size_t fake_stdout_len;

void fake_console(int tty, const char *input, size_t len)
{
	pthread_mutex_lock(&con_m);
	con_on = 1;
	con_tty = tty;
	con_len = len < sizeof con_in ? len : sizeof con_in;
	memcpy(con_in, input, con_len);
	con_at = 0;
	fake_stdout_len = 0;
	pthread_mutex_unlock(&con_m);
}

/* MSRD: the next piece, or what of it fits; 0 when nothing is waiting. */
int fake_con_empty;

static long con_read(char *buf, size_t want)
{
	if (fake_con_empty) return fake_con_empty--, 0;
	pthread_mutex_lock(&con_m);
	size_t end = con_at;
	while (end < con_len && con_in[end]) end++;
	size_t n = end - con_at < want ? end - con_at : want;
	memcpy(buf, con_in + con_at, n);
	con_at += n;
	if (con_at == end && con_at < con_len) con_at++;   /* past the separator */
	pthread_mutex_unlock(&con_m);
	return n;
}

static long con_write(const char *buf, size_t n)
{
	if (fake_con_full) return fake_con_full < 0 ? -EPIPE : (fake_con_full--, -EAGAIN);
	pthread_mutex_lock(&con_m);
	size_t room = sizeof fake_stdout - fake_stdout_len, kept = n < room ? n : room;
	memcpy(fake_stdout + fake_stdout_len, buf, kept), fake_stdout_len += kept;
	pthread_mutex_unlock(&con_m);
	return 0;
}

const char *const *fake_names;
size_t fake_nnames;
long fake_list_calls;

struct fake_child fake_child;
int fake_spawn_cap;
int fake_spawn_routes, fake_con_full;
int fake_store_replaces;
unsigned long fake_max_file;
long fake_renames, fake_unlinks;

/* The request of MkProcSpawn (src/syscall/microkernel/proc_spawn/request.rs). */
struct fake_spawn_req {
	uint64_t elf, cert, manifest, trailer, caps, args;
	uint32_t elf_len, cert_len, manifest_len, trailer_len, args_len, reserved;
};

static long child_call(long n, long a, long b, long c)
{
	struct fake_child *k = &fake_child;
	switch (n) {
	case MK_CAP_CHECK:
		return a == __nonos_pid && (uint64_t)b == (1ULL << 44) ? fake_spawn_cap : 0;
	case MK_PROC_SPAWN: {
		const struct fake_spawn_req *r = (const void *)a;
		if (!fake_spawn_cap) { k->called_without_cap = 1; return -1; }   /* the kernel would end the capsule */
		/* stdio_route::Routes::from_request: only the two fields, and stdin
		 * values 0 and 1. */
		if (r->reserved && (!fake_spawn_routes || (r->reserved & ~0x33u) || ((r->reserved >> 4) & 3) > 1))
			return -EINVAL;
		if (!r->args_len || r->args_len > sizeof k->args) return -EINVAL;
		k->routes = r->reserved;
		k->spawned = 1;
		k->pid = 600;
		k->lens[0] = r->elf_len; k->lens[1] = r->cert_len;
		k->lens[2] = r->manifest_len; k->lens[3] = r->trailer_len;
		memcpy(k->args, (const void *)r->args, r->args_len);
		k->args_len = r->args_len;
		return k->pid;
	}
	case MK_PROC_INPUT:
		if (!k->spawned || (uint32_t)a != k->pid) return -EPERM;
		if (!c) { k->stdin_closed = 1; return 0; }
		if (k->stdin_nomem) return -ENOMEM;
		if (k->stdin_len + c > sizeof k->stdin_got) return -EBUSY;
		memcpy(k->stdin_got + k->stdin_len, (const void *)b, c);
		k->stdin_len += c;
		return c;
	case MK_PROC_OUTPUT: {
		if (!k->spawned || (uint32_t)a != k->pid) return -EPERM;
		if (k->out_at >= k->out_len) return 0;
		size_t end = k->out_at;
		while (end < k->out_len && k->output[end]) end++;
		size_t len = end - k->out_at < (size_t)c ? end - k->out_at : (size_t)c;
		memcpy((void *)b, k->output + k->out_at, len);
		k->out_at += len;
		if (k->out_at == end && end < k->out_len) k->out_at++;
		return len;
	}
	case MK_PID_ALIVE:
		if (fake_threads_alive && our_thread(a)) return 1;
		return k->spawned && (uint32_t)a == k->pid && k->alive;
	case MK_WAIT:
		if (!k->spawned || (uint32_t)a != k->pid) return -ECHILD;
		if (k->alive) { if (b) sched_yield(); return -ETIMEDOUT; }
		return k->exit_code;
	}
	return -ENOSYS;
}

long fake_redirect_sets, fake_redirect_marks, fake_redirect_tid;
int fake_procstat_on;

/* MkProcStat (procstat_header.rs, version 4): known numbers, so sysinfo can
 * be held to them; 7 processes, a header word count of 22. */
static long fake_procstat(uint64_t *h, long max)
{
	if (!fake_procstat_on) return -ENOSYS;
	if (!h || !max) return 7;
	memset(h, 0, 22 * sizeof *h);
	h[1] = (uint64_t)4 << 32 | 1;
	h[2] = 1024;                  /* mem_total_kb */
	h[3] = 2048; h[4] = 1024;     /* load 1.00 and 0.50, 11 fractional bits */
	h[7] = 512;                   /* mem_free_kb */
	h[10] = 5500;                 /* uptime_ms */
	return 1;
}

long __nonos_trap(long n, long a, long b, long c, long d, long e, long f)
{
	long hooked;
	if (fake_kernel_hook && fake_kernel_hook(n, a, b, c, &hooked)) return hooked;
	if (n == MK_CAP_CHECK || n == MK_PROC_SPAWN || n == MK_PROC_INPUT || n == MK_PROC_OUTPUT
	    || n == MK_PID_ALIVE || n == MK_WAIT) {
		pthread_mutex_lock(&con_m);
		long r = child_call(n, a, b, c);
		pthread_mutex_unlock(&con_m);
		return r;
	}
	if (n == MK_TTY_QUERY)
		return con_on && a >= 0 && a <= 2 && (con_tty >> a & 1) ? (24L << 16 | 80) : -ENOTTY;
	if (n == MK_STDIN_READ && con_on) return con_read((char *)a, b);
	if (n == MK_STDOUT_WRITE && con_on) return con_write((const char *)a, b);
	if (n == MK_GETPID) return tid();
	if (n == MK_EXIT) {
		/* The calling thread ends with its code, which exit_group_tests.c reads. */
		__atomic_store_n(&fake_exit_code, a, __ATOMIC_SEQ_CST);
		__atomic_fetch_add(&fake_exits, 1, __ATOMIC_SEQ_CST);
		pthread_exit(0);
	}
	if (n == MK_PROC_STAT) return fake_procstat_on == 2 ? fake_procstat_rows((uint64_t *)a, b) : fake_procstat((uint64_t *)a, b);
	if (n == MK_THREAD_REDIRECT) {
		/* Set and mark are counted; a resume is never reached here. */
		if (a == 0) __atomic_fetch_add(&fake_redirect_sets, 1, __ATOMIC_SEQ_CST);
		if (a == 1) { __atomic_fetch_add(&fake_redirect_marks, 1, __ATOMIC_SEQ_CST); fake_redirect_tid = b; }
		return 0;
	}
	if (n == MK_IPC_SEND_PID) {
		if (fake_wake_refused) return -EPERM;
		if (!our_thread(a)) return -ENOENT;
		long put = inbox_put(a, tid(), (const void *)b, c);
		if (!put) __atomic_fetch_add(&fake_wakes_sent, 1, __ATOMIC_SEQ_CST);
		return put;
	}
	if (n == MK_IPC_RECV_FROM) {
		/* Endpoint 0, the inbox of the caller; timeout 0 waits without end,
		 * u64 max not at all (wait_rule.rs). */
		if (a != 0) return -EACCES;
		if (fake_recv_from_refused) return fake_recv_from_refused;
		struct timespec until;
		clock_gettime(CLOCK_REALTIME, &until);
		until.tv_sec += (unsigned long)d / 1000;
		until.tv_nsec += ((unsigned long)d % 1000) * 1000000;
		if (until.tv_nsec >= 1000000000) { until.tv_sec++; until.tv_nsec -= 1000000000; }
		pthread_mutex_lock(&inbox_m);
		struct inbox *ib = inbox_of(tid());
		long r = -ETIMEDOUT;
		__atomic_fetch_add(&fake_inbox_waits, 1, __ATOMIC_SEQ_CST);
		while (ib && !ib->n) {
			if ((unsigned long)d == ~0UL) { r = -EAGAIN; break; }
			if (!d) pthread_cond_wait(&inbox_c, &inbox_m);
			else if (pthread_cond_timedwait(&inbox_c, &inbox_m, &until) == ETIMEDOUT) break;
		}
		if (ib && ib->n) {
			r = ib->len[0] < (size_t)c ? ib->len[0] : (size_t)c;
			memcpy((void *)b, ib->msg[0], r);
			if (e) memcpy((void *)e, &ib->from[0], 4);
			ib->n--;
			memmove(ib->len, ib->len + 1, ib->n * sizeof ib->len[0]);
			memmove(ib->from, ib->from + 1, ib->n * sizeof ib->from[0]);
			memmove(ib->msg, ib->msg + 1, ib->n * sizeof ib->msg[0]);
		}
		pthread_mutex_unlock(&inbox_m);
		return r;
	}
	if (n == MK_FUTEX_WAIT || n == MK_FUTEX_WAKE) return fake_futex(n, a, b, c);   /* fake_futex.c */
	if (n == MK_YIELD) { fake_yields++; sched_yield(); return 0; }
	if (n == CRYPTO_RANDOM) { memset((void *)a, 0x5a, b); return 0; }
	if (n == MK_TIME_MONO || n == MK_TIME_MILLIS || n == MK_CPU_TIME) return fake_clock(n, a);   /* fake_clock.c */
	if (n == MK_MMAP || n == MK_MUNMAP || n == MK_MPROTECT) return fake_mem(n, a, b, c);   /* fake_mem.c */
	if (n == MK_ARGS) {
		/* src/syscall/microkernel/process/args.rs: the size when the buffer
		 * is too small, and then nothing copied. The blob may grow between
		 * the size query and the copy. */
		size_t len = args_len + (args_asked++ ? args_grow : 0);
		if ((size_t)b < len) return len;
		memcpy((void *)a, args_blob, args_len);
		return len;
	}
	return -ENOSYS;
}

int fake_yields, fake_sleeps;
unsigned long fake_slept_ms;

void __nonos_sleep_ms(unsigned long ms)
{
	fake_sleeps++;
	fake_slept_ms += ms;
	struct timespec ts = { ms / 1000, (ms % 1000) * 1000000 };
	nanosleep(&ts, 0);
}

long __nonos_now_wall_ms(void)
{
	struct timespec ts;
	clock_gettime(CLOCK_REALTIME, &ts);
	return ts.tv_sec * 1000 + ts.tv_nsec / 1000000;
}

long __nonos_now_mono_ms(void)
{
	struct timespec ts;
	clock_gettime(CLOCK_MONOTONIC, &ts);
	return ts.tv_sec * 1000 + ts.tv_nsec / 1000000;
}

__attribute__((weak)) unsigned long __nonos_limit(int res) { (void)res; return RLIM_INFINITY; }
