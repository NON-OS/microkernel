/* A program that traps into the kernel by itself, where a NONOS program
 * asks the C library: nonos-ruby-cc must refuse to link it (run.sh). */
static long trap(void)
{
#if defined(__x86_64__)
	long r;
	__asm__ volatile("syscall" : "=a"(r) : "a"(39L) : "rcx", "r11", "memory");
	return r;
#else
	register long x8 __asm__("x8") = 172, x0 __asm__("x0");
	__asm__ volatile("svc #0" : "=r"(x0) : "r"(x8) : "memory");
	return x0;
#endif
}

int main(void)
{
	return (int)trap();
}
