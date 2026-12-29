/* Batch checkpoints, resource limits and the monotonic timer. */
enum { C_PASS, C_FAIL, C_CRASH, C_TIMEOUT, C_KNOWN };
static int counts[5];           /* across every batch of this boot */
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
 * leave the previous mark behind. A mark that is not written is
 * said on the console, so a crash found later is not charged to the
 * wrong test unseen. */
static void mark(int i, char state)
{
	char b[96];
	int n = snprintf(b, sizeof b, "%6d %c %6d %6d %6d %6d %6d\n", i, state,
		counts[C_PASS], counts[C_FAIL], counts[C_CRASH], counts[C_TIMEOUT], counts[C_KNOWN]);
	if (at_fd < 0) return;
	pthread_mutex_lock(&at_lock);
	ssize_t w = pwrite(at_fd, b, n, 0);
	pthread_mutex_unlock(&at_lock);
	if (w != n) record("MARK %d %c not written: %s\n", i, state, w < 0 ? strerror(errno) : "short write");
}

/* The limits the runner started with, put back after each case. A case
 * that sets a limit gets both of its values: a hard limit it lowers cannot be
 * raised again in this process, so such a case ends its batch
 * (build-libc-test.sh flags it as one that keeps what it takes), and the
 * next case starts in a fresh process with the limits of the runner. */
static struct rlimit saved[RLIM_NLIMITS];
int t_setrlimit(int r, const struct rlimit *rl)
{
	return setrlimit(r, rl);
}
