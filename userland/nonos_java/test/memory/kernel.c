/* The two memory calls of the NONOS kernel, on this Linux host, for
 * memory.sh; every other call goes to the fake kernel of the C library
 * tests (fake.c, its trap renamed fake_trap). As src/syscall/microkernel/
 * memory/mmap.rs answers them: write and execute together are refused, a
 * fixed range with a page mapped already is refused (EINVAL, which the C
 * library reports as EEXIST for MAP_FIXED_NOREPLACE and ENOMEM for a
 * MAP_FIXED it does not serve), and a mapping with neither read, write nor
 * execute is not reachable by the program (perms.rs). MkMprotect changes
 * the protection in place, its pages kept, write and execute together
 * refused (mprotect.rs). Built with the -include shim.h of those tests,
 * which gives nonos.h. */
#include <errno.h>
#include <sys/mman.h>

#include "pthread_impl.h"

long fake_trap(long n, long a, long b, long c, long d, long e, long f);

/* What sys_tests.c of those tests gives the C library in place of musl:
 * the thread of the caller; the thread exit and the cancellation point,
 * which a call of memory never reaches. */
static __thread struct fake_pthread me;
struct fake_pthread *fake_self(void) { return &me; }
_Noreturn void __nonos_exit_thread(int code) { (void)code; pthread_exit(0); }
void fake_testcancel(void) {}

long __nonos_trap(long n, long a, long b, long c, long d, long e, long f)
{
	if (n == MK_MMAP) {
		int prot = (int)c;
		if ((c & PROT_WRITE) && (c & PROT_EXEC)) return -EINVAL;
		int flags = MAP_PRIVATE | MAP_ANONYMOUS | (a ? MAP_FIXED_NOREPLACE : 0);
		void *p = mmap((void *)a, (size_t)b, prot, flags, -1, 0);
		if (p == MAP_FAILED) return errno == EEXIST ? -EINVAL : -errno;
		return (long)p;
	}
	if (n == MK_MUNMAP) return munmap((void *)a, (size_t)b) ? -errno : 0;
	if (n == MK_MPROTECT) {
		if ((c & PROT_WRITE) && (c & PROT_EXEC)) return -EINVAL;
		return mprotect((void *)a, (size_t)b, (int)c) ? -errno : 0;
	}
	return fake_trap(n, a, b, c, d, e, f);
}
