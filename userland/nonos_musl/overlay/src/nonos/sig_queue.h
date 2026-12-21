/*
 * The queue of real-time signals for deliver_pending of sig.c, included in
 * it for its state (adr/0007-thread-signals-realtime.md): the ones this
 * thread raised count here, those other threads sent in the table
 * (rt_queue.c). Each is delivered once, those raised here first.
 */
static __thread unsigned char raised_rt[RT_COUNT];
/* The entry of this thread in the table, -1 until known (own_slot of
 * sig_taken.h). The main thread has entry 0. */
static __thread int slot = -1;

/* One of real-time sig for delivery, and its bit pending again while more
 * of it are queued; 0 when none is left to deliver. */
static int rt_take(int sig)
{
	unsigned char *n = &raised_rt[sig - RT_FIRST];
	if (*n) {
		--*n;
		/* The table may hold more of it, its bit already taken. */
		if (*n || slot >= 0) pending |= BIT(sig);
		return 1;
	}
	int got = slot >= 0 ? __nonos_rt_dequeue(slot, sig) : 0;
	if (got == 2) pending |= BIT(sig);
	return got;
}

/* A real-time signal this thread raises at itself queues as one sent does. */
static long rt_raise(int sig)
{
	unsigned char *n = &raised_rt[sig - RT_FIRST];
	if (*n >= RT_QUEUE_MAX) return -EAGAIN;
	++*n;
	return 0;
}
