/*
 * The memory calls of the probe (probe_shim.c), answered as
 * userland/nonos_musl/overlay/src/nonos/map.c answers them: an anonymous
 * mapping and a private one of a file reach this host, a shared or an
 * executable file mapping is ENODEV (map_file.c), and mprotect is
 * ENOSYS unless its range lies inside one mapped PROT_NONE.
 */

/* The ranges mapped PROT_NONE, as map.c keeps them in its table (map_table.c). */
#define NONE_MAX 256
static struct { uintptr_t base; size_t len; } none[NONE_MAX];
static int none_lock;

static void none_add(uintptr_t b, size_t l)
{
	for (int i = 0; i < NONE_MAX; i++)
		if (!none[i].len) { none[i].base = b; none[i].len = l; return; }
}

static int none_take(uintptr_t b, size_t l)
{
	for (int i = 0; i < NONE_MAX; i++) {
		uintptr_t rb = none[i].base, re = rb + none[i].len;
		if (!none[i].len || b < rb || b + l > re) continue;
		none[i].len = b - rb;
		if (b + l < re) none_add(b + l, re - (b + l));
		return 1;
	}
	return 0;
}

static void none_forget(uintptr_t b, size_t l)
{
	for (int i = 0; i < NONE_MAX; i++)
		if (none[i].len && none[i].base >= b && none[i].base + none[i].len <= b + l) none[i].len = 0;
}

static long memory(long n, long a, long b, long c, long d, long e, long f)
{
	long r = 0;
	size_t len = ((size_t)b + 4095) & ~(size_t)4095;
	if (n == SYS_mmap && !(d & MAP_ANONYMOUS) && ((d & MAP_TYPE) != MAP_PRIVATE || (c & PROT_EXEC)))
		return say("refused ", n, -ENODEV);
	while (__atomic_exchange_n(&none_lock, 1, __ATOMIC_ACQUIRE)) ;
	if (n == SYS_mmap) {
		r = raw(n, a, b, c, d, e, f);
		if (c == PROT_NONE && (unsigned long)r < -4095UL) none_add(r, len);
	} else if (n == SYS_munmap) {
		none_forget(a, len);
		r = raw(n, a, b, c, d, e, f);
	} else if (!none_take(a, len)) {
		r = -ENOSYS;
	} else {
		if (c == PROT_NONE) none_add(a, len);
		r = raw(n, a, b, c, d, e, f);
	}
	__atomic_store_n(&none_lock, 0, __ATOMIC_RELEASE);
	return r == -ENOSYS ? say("refused ", n, r) : r;
}
