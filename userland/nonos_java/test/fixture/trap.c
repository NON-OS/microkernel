/* An object that traps into the kernel by itself, which check-native.sh
 * must refuse in an archive of the build. */
long fixture_own_trap(long n)
{
	long r;
	__asm__ volatile ("syscall" : "=a"(r) : "a"(n) : "rcx", "r11", "memory");
	return r;
}
