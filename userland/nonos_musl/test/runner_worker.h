/* Start the worker before a case can exhaust memory. The worker takes
 * one case from job at a time. A timeout ends the worker, and the next
 * threaded case starts a replacement. */
struct job {
	pthread_mutex_t m;
	pthread_cond_t c;
	int i;                      /* the test to run, -1 for none */
	volatile int done, r;
	volatile long tid;          /* thread id used to end the worker */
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

/* Run a case on the main thread unless it can start threads. Threaded
 * cases use the worker so the main thread can enforce the deadline. */
static int run(int i)
{
	if (!(t_table[i].flags & T_THREADS)) {
		char *targv[] = { (char *)t_table[i].name, 0 };
		int k = setjmp(back);
		errno = 0;              /* as a new process starts */
		return k ? k & 0xff : t_table[i].fn(1, targv);
	}
	if (!worker_up) {
		int e = start_worker();
		if (e) {
			record("  could not start a thread for %s: %s\n", t_table[i].name, strerror(e));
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
	record("TIMEOUT %s\n", t_table[i].name);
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
		record("  could not end it: %s\n", strerror(errno));
		return -1;
	}
	/* The ended worker may have held job.m: start the next one afresh. */
	worker_up = 0;
	job = (struct job){ PTHREAD_MUTEX_INITIALIZER, PTHREAD_COND_INITIALIZER, -1 };
	return -1;
}
