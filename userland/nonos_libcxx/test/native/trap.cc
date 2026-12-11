// A program that traps into the kernel by itself: the machine trap, written
// here and not reached through the NONOS C library. check-native.sh expects
// tools/nonos-native-check to refuse the object and the linked program.
extern "C" __attribute__((noinline)) long own_trap(long number) {
#if defined(__x86_64__)
	long answer;
	__asm__ volatile("syscall" : "=a"(answer) : "a"(number) : "rcx", "r11", "memory");
	return answer;
#elif defined(__aarch64__)
	register long x8 __asm__("x8") = number;
	register long x0 __asm__("x0") = 0;
	__asm__ volatile("svc #0" : "+r"(x0) : "r"(x8) : "memory");
	return x0;
#else
#error "no port for this machine"
#endif
}

int main() {
	return static_cast<int>(own_trap(39));
}
