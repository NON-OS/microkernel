/*
 * Runs the libc-test tests linked into this program, in order. Every test
 * prints
 *     RUN <i> <name>   then   PASS <name> | FAIL <name> (status N)
 * and the listed skips print SKIP <name>: <reason>.
 *
 * A test that starts threads runs on a worker thread (run() says why),
 * which the main thread hands it to and waits for. A test still running after TEST_SECONDS is ended from the main
 * thread with kill(tid, SIGKILL): NONOS lets a thread end a thread it
 * started (MKIL, parent to child), but has no group exit and no way for a
 * thread to end its parent, so this is the only way a hang can be stopped
 * from inside. Such a test prints TIMEOUT <name> and counts as a timeout.
 * Threads the test itself started are left blocked where they are. A test
 * that dies holding a lock the runner needs (stdout'sthose of , malloc) would stop
 * the run; none of the tests known to hang do.
 *
 * A test that ends the whole process instead is found by the next run:
 * /tmp/libc-test.at holds one line
 *     <index> <state> <pass> <fail> <crash> <timeout>
 * with state r (test <index> was running), n (the batch ended cleanly and
 * <index> is next), t (a host baseline ended itself on a timeout, as a
 * SIGKILL to a Linux thread ends the process) or d (every test has run),
 * and `libc-test resume` reports an r as CRASH, a t as a timeout, and goes
 * on after it; after a d it gives the same summary again. The d is written
 * where the batches' marks are, because a test that fills memory and keeps
 * it (setenv-oom) can leave the rest of the run unable to make new files. A batch stops starting tests after BATCH_SECONDS, so the Terminal
 * is never held for long. The last line is the summary, with the counts of
 * every batch in this boot.
 */
#include <errno.h>
#include <fcntl.h>
#include <sys/resource.h>
#include <pthread.h>
#include <setjmp.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <signal.h>
#include <sys/syscall.h>
#include <sys/utsname.h>
#include <time.h>
#include <unistd.h>

extern const struct { const char *name; int (*fn)(int, char **); int threads; } t_table[];
extern const char *t_skips[][2];
extern volatile int t_status;

static jmp_buf back;

/* What a test exit(), _exit() and abort() call instead (build-libc-test.sh). */
_Noreturn void t_exit(int s) { fflush(0); longjmp(back, 0x100 | (s & 0xff)); }
_Noreturn void t__exit(int s) { longjmp(back, 0x100 | (s & 0xff)); }
_Noreturn void t_abort(void) { longjmp(back, 0x100 | 134); }
pid_t t_fork(void) { errno = ENOSYS; return -1; }
/* NONOS has no exec in place: a program is replaced by nothing. */
int t_execl(const char *p, const char *a, ...) { (void)p; (void)a; errno = ENOSYS; return -1; }
int t_execle(const char *p, const char *a, ...) { (void)p; (void)a; errno = ENOSYS; return -1; }
int t_execv(const char *p, char *const a[]) { (void)p; (void)a; errno = ENOSYS; return -1; }
int t_execve(const char *p, char *const a[], char *const e[]) { (void)p; (void)a; (void)e; errno = ENOSYS; return -1; }
int t_fexecve(int f, char *const a[], char *const e[]) { (void)f; (void)a; (void)e; errno = ENOSYS; return -1; }

/* Another suite linked around this runner (libcxx-test) keeps its own place. */
#ifndef AT_FILE
#define AT_FILE "/tmp/libc-test.at"
#define DONE_FILE "/tmp/libc-test.done"
#endif
#define TEST_SECONDS 120
#define BATCH_SECONDS 240

enum { C_PASS, C_FAIL, C_CRASH, C_TIMEOUT };
static int counts[4];           /* across every batch of this boot */
static volatile long started;

/* Opened once, before any test can lower the descriptor or memory limits. */
static int at_fd = -1;
static pthread_mutex_t at_lock = PTHREAD_MUTEX_INITIALIZER;

static long now(void)
{
	struct timespec ts;
	clock_gettime(CLOCK_MONOTONIC, &ts);
	return ts.tv_sec;
}

/* Every line has the same width, so one pwrite replaces the last in place:
 * no truncate, which a test that fills memory can leave failing and so
 * leave the mark of the previous test behind. A mark that is not written is
 * said on the console, so a crash found later is not charged to the
 * wrong test unseen. */
static void mark(int i, char state)
{
	char b[96];
	int n = snprintf(b, sizeof b, "%6d %c %6d %6d %6d %6d\n", i, state,
		counts[C_PASS], counts[C_FAIL], counts[C_CRASH], counts[C_TIMEOUT]);
	if (at_fd < 0) return;
	pthread_mutex_lock(&at_lock);
	ssize_t w = pwrite(at_fd, b, n, 0);
	pthread_mutex_unlock(&at_lock);
	if (w != n) printf("MARK %d %c not written: %s\n", i, state, w < 0 ? strerror(errno) : "short write");
}

/* What a test setrlimit() calls (build-libc-test.sh): only the soft limit
 * moves, so the runner can put it back after the test. */
static struct rlimit saved[RLIM_NLIMITS];
int t_setrlimit(int r, const struct rlimit *rl)
{
	struct rlimit cur;
	if (getrlimit(r, &cur)) return -1;
	if (rl->rlim_cur > cur.rlim_max) { errno = EINVAL; return -1; }
	cur.rlim_cur = rl->rlim_cur;
	return setrlimit(r, &cur);
}

/* Where the last batch left off; returns the index to start from. */
static int resume(int n, int *first)
{
	FILE *f = fopen(AT_FILE, "r");
	int at, from = 0;
	char state;
	if (f && fscanf(f, "%d %c %d %d %d %d", &at, &state, &counts[C_PASS],
	                &counts[C_FAIL], &counts[C_CRASH], &counts[C_TIMEOUT]) == 6
	    && at >= 0 && at <= n) {
		*first = 0;
		if (state == 'n') {
			from = at;
		} else if (state == 'd') {
			from = n;
		} else {
			if (at < n && state == 't') {
				counts[C_TIMEOUT]++;
				printf("FAIL %s (timed out after %d s)\n", t_table[at].name, TEST_SECONDS);
			} else if (at < n) {
				counts[C_CRASH]++;
				printf("CRASH %s\n", t_table[at].name);
			}
			from = at + 1;
		}
	}
	if (f) fclose(f);
	return from;
}

/* Tests that start threads run on a worker thread, made before any test
 * can fill memory: tests that fill it to its limit (common/memfill.c) never
 * give it back, and a thread stack and TLS mapped after them would not
 * fit. The worker takes one test at a time from `job`. A worker ended for a
 * hang is replaced by a new one, which may then fail to start; that is
 * reported, never hidden. */
struct job {
	pthread_mutex_t m;
	pthread_cond_t c;
	int i;                      /* the test to run, -1 for none */
	volatile int done, r;
	volatile long tid;          /* the thread of the worker id, to end it */
};
static struct job job = { PTHREAD_MUTEX_INITIALIZER, PTHREAD_COND_INITIALIZER, -1 };
static int worker_up;

static void *worker(void *p)
{
	(void)p;
	job.tid = syscall(SYS_gettid);
	for (;;) {
		pthread_mutex_lock(&job.m);
		while (job.i < 0) pthread_cond_wait(&job.c, &job.m);
		int i = job.i;
		pthread_mutex_unlock(&job.m);
		char *targv[] = { (char *)t_table[i].name, 0 };
		int k = setjmp(back);
		errno = 0;              /* as a new process starts */
		int r = k ? k & 0xff : t_table[i].fn(1, targv);
		pthread_mutex_lock(&job.m);
		job.r = r;
		job.i = -1;
		job.done = 1;
		pthread_mutex_unlock(&job.m);
	}
	return 0;
}

static int start_worker(void)
{
	pthread_attr_t a;
	pthread_t t;
	pthread_attr_init(&a);
	pthread_attr_setstacksize(&a, 8 << 20);   /* what a main thread would have */
	job.tid = 0;
	int e = pthread_create(&t, &a, worker, 0);
	pthread_attr_destroy(&a);
	if (e) return e;
	pthread_detach(t);
	while (!job.tid) sched_yield();
	worker_up = 1;
	return 0;
}

/* Runs test i: its status, or -1 once it has been ended for running past
 * TEST_SECONDS. A test that starts no threads runs on the main thread, as
 * it would alone. One that starts threads, the only kind that has hung on
 * NONOS (thread cancellation, a join on a thread that never ends), runs on
 * a thread of its own so that a hang can be ended: on NONOS today that also
 * puts its own allocations on a thread, where the kernel per-thread VA
 * allocator (a kernel bug, reported) can hand out addresses already in
 * use, so a failure of such a test may be that bug, not that of the library. */
static int run(int i)
{
	if (!t_table[i].threads) {
		char *targv[] = { (char *)t_table[i].name, 0 };
		int k = setjmp(back);
		errno = 0;              /* as a new process starts */
		return k ? k & 0xff : t_table[i].fn(1, targv);
	}
	if (!worker_up) {
		int e = start_worker();
		if (e) {
			printf("  could not start a thread for %s: %s\n", t_table[i].name, strerror(e));
			return 1;
		}
	}
	pthread_mutex_lock(&job.m);
	job.done = 0;
	job.i = i;
	pthread_cond_signal(&job.c);
	pthread_mutex_unlock(&job.m);
	while (!job.done && now() - started <= TEST_SECONDS) {
		struct timespec ts = { 0, 50 * 1000 * 1000 };
		nanosleep(&ts, 0);
	}
	if (job.done) return job.r;
	printf("TIMEOUT %s\n", t_table[i].name);
	fflush(stdout);
	struct utsname u;
	if (uname(&u) || strcmp(u.sysname, "NONOS")) {
		/* A host baseline: SIGKILL to a thread ends the whole process
		 * there, so end it here and let the next run count the timeout. */
		mark(i, 't');
		_exit(124);
	}
	/* EPERM here means the worker is already gone: the kernel keeps no
	 * parent link for a thread that has died and been reaped, and answers
	 * EPERM rather than say whether an arbitrary pid is alive. The test
	 * ended its own thread, which is a crash, not a hang. */
	if (kill(job.tid, SIGKILL)) {
		int gone = errno == EPERM;
		worker_up = 0;
		job = (struct job){ PTHREAD_MUTEX_INITIALIZER, PTHREAD_COND_INITIALIZER, -1 };
		if (gone) return -2;
		printf("  could not end it: %s\n", strerror(errno));
		return -1;
	}
	/* The ended worker may have held job.m: start the next one afresh. */
	worker_up = 0;
	job = (struct job){ PTHREAD_MUTEX_INITIALIZER, PTHREAD_COND_INITIALIZER, -1 };
	return -1;
}

int main(int argc, char **argv)
{
	int from = 0, n = 0, first = 1, skip = 0;
	while (t_table[n].name) n++;
	setvbuf(stdout, 0, _IOLBF, 0);
	if (argc > 1 && !strcmp(argv[1], "resume")) {
		if (!access(DONE_FILE, F_OK)) {
			printf("SUMMARY already complete in this boot\n");
			return 0;
		}
		from = resume(n, &first);
	} else if (argc > 1) {
		from = atoi(argv[1]);
	}
	at_fd = open(AT_FILE, O_RDWR | O_CREAT, 0644);
	if (start_worker()) {
		printf("could not start the worker thread for tests that start threads\n");
		return 2;
	}
	for (int r = 0; r < RLIM_NLIMITS; r++) getrlimit(r, &saved[r]);
	for (int i = 0; t_skips[i][0]; i++, skip++)
		if (first) printf("SKIP %s: %s\n", t_skips[i][0], t_skips[i][1]);
	long batch = now();
	for (int i = from; i < n; i++) {
		if (i > from && now() - batch > BATCH_SECONDS) {
			mark(i, 'n');
			printf("BATCH stops before %d %s: run libc-test resume\n", i, t_table[i].name);
			fflush(stdout);
			return 0;
		}
		printf("RUN %d %s\n", i, t_table[i].name);
		fflush(stdout);
		t_status = 0;
		started = now();
		mark(i, 'r');
		int r = run(i);
		fflush(stdout);
		for (int r2 = 0; r2 < RLIM_NLIMITS; r2++) setrlimit(r2, &saved[r2]);
		if (r == -2) { counts[C_CRASH]++; printf("CRASH %s (its thread died)\n", t_table[i].name); }
		else if (r < 0) { counts[C_TIMEOUT]++; printf("FAIL %s (timed out after %d s)\n", t_table[i].name, TEST_SECONDS); }
		else if (r == 0 && t_status == 0) { counts[C_PASS]++; printf("PASS %s\n", t_table[i].name); }
		else { counts[C_FAIL]++; printf("FAIL %s (status %d)\n", t_table[i].name, r ? r : t_status); }
	}
	mark(n, 'd');
	close(at_fd);
	close(open(DONE_FILE, O_WRONLY | O_CREAT, 0644));
	printf("SUMMARY total %d pass %d fail %d crash %d timeout %d skip %d\n", n + skip,
		counts[C_PASS], counts[C_FAIL], counts[C_CRASH], counts[C_TIMEOUT], skip);
	fflush(stdout);
	return counts[C_FAIL] + counts[C_CRASH] + counts[C_TIMEOUT] != 0;
}
