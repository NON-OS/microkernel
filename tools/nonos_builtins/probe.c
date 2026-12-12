/* The half float builtins of the NONOS_RT archive, called as clang calls
 * them: each _Float16 where the psABI of the target passes it. Freestanding,
 * linked with that archive alone, so no other runtime answers a call.
 * Prints each wrong result and a count, and exits with the number wrong. */
typedef unsigned short u16;
typedef unsigned int u32;
typedef unsigned long long u64;

float __extendhfsf2(_Float16 a);
double __extendhfdf2(_Float16 a);
_Float16 __truncsfhf2(float a);
_Float16 __truncdfhf2(double a);

static volatile u16 opaque;
static u32 checks, wrong;

static _Float16 half(u16 bits) { opaque = bits; union { u16 u; _Float16 h; } v = { opaque }; return v.h; }
static u16 hbits(_Float16 h) { union { _Float16 h; u16 u; } v = { h }; return v.u; }
static u32 fbits(float f) { union { float f; u32 u; } v = { f }; return v.u; }
static u64 dbits(double d) { union { double d; u64 u; } v = { d }; return v.u; }
static float flt(u32 bits) { union { u32 u; float f; } v = { bits }; return v.f; }
static double dbl(u64 bits) { union { u64 u; double d; } v = { bits }; return v.d; }

static long sys3(long n, long a, long b, long c)
{
	long r;
#if defined(__x86_64__)
	__asm__ volatile("syscall" : "=a"(r) : "a"(n), "D"(a), "S"(b), "d"(c) : "rcx", "r11", "memory");
#elif defined(__aarch64__)
	register long x8 __asm__("x8") = n, x0 __asm__("x0") = a, x1 __asm__("x1") = b, x2 __asm__("x2") = c;
	__asm__ volatile("svc #0" : "+r"(x0) : "r"(x8), "r"(x1), "r"(x2) : "memory");
	r = x0;
#endif
	return r;
}
#if defined(__x86_64__)
enum { SYS_WRITE = 1, SYS_EXIT = 231 };
#else
enum { SYS_WRITE = 64, SYS_EXIT = 94 };
#endif

static void out(const char *s) { long n = 0; while (s[n]) n++; sys3(SYS_WRITE, 1, (long)s, n); }
static void num(u64 x, unsigned base)
{
	char b[24];
	int i = 23;
	b[i] = 0;
	do b[--i] = "0123456789abcdef"[x % base]; while (x /= base);
	if (base == 16) { b[--i] = 'x'; b[--i] = '0'; }
	out(b + i);
}
static void check(const char *what, u64 got, u64 want)
{
	checks++;
	if (got == want) return;
	wrong++;
	out(what); out(": "); num(got, 16); out(" where "); num(want, 16); out(" is right\n");
}
static int nan16(u16 h) { return (h & 0x7c00) == 0x7c00 && (h & 0x3ff); }

static const struct { u16 h; u32 f; u64 d; const char *what; } known[] = {
	{ 0x3c00, 0x3f800000, 0x3ff0000000000000ull, "1.0" },
	{ 0x7bff, 0x477fe000, 0x40effc0000000000ull, "65504" },
	{ 0x8000, 0x80000000, 0x8000000000000000ull, "-0.0" },
	{ 0x0001, 0x33800000, 0x3e70000000000000ull, "subnormal 2^-24" },
	{ 0x03ff, 0x387fc000, 0x3f0ff80000000000ull, "subnormal max" },
	{ 0x7c00, 0x7f800000, 0x7ff0000000000000ull, "inf" },
	{ 0xfc00, 0xff800000, 0xfff0000000000000ull, "-inf" },
	{ 0x7e00, 0x7fc00000, 0x7ff8000000000000ull, "nan" },
	{ 0xb865, 0xbf0ca000, 0xbfe1940000000000ull, "-0.5493" },
};

int probe_main(void)
{
	for (unsigned i = 0; i < sizeof known / sizeof known[0]; i++) {
		check(known[i].what, fbits(__extendhfsf2(half(known[i].h))), known[i].f);
		check(known[i].what, dbits(__extendhfdf2(half(known[i].h))), known[i].d);
		check(known[i].what, hbits(__truncsfhf2(flt(known[i].f))), known[i].h);
		check(known[i].what, hbits(__truncdfhf2(dbl(known[i].d))), known[i].h);
	}
	check("65520 rounds to inf", hbits(__truncsfhf2(65520.0f)), 0x7c00);
	check("2^-25 rounds to 0", hbits(__truncdfhf2(0x1p-25)), 0);
	for (u32 h = 0; h <= 0xffff; h++) {
		u16 f = hbits(__truncsfhf2(__extendhfsf2(half(h))));
		u16 d = hbits(__truncdfhf2(__extendhfdf2(half(h))));
		if (nan16(h)) { check("nan via float", nan16(f), 1); check("nan via double", nan16(d), 1); continue; }
		check("round trip via float", f, h);
		check("round trip via double", d, h);
	}
	out("probe: "); num(checks, 10); out(" checks, "); num(wrong, 10); out(" wrong\n");
	return wrong > 255 ? 255 : (int)wrong;
}

#if defined(__x86_64__)
__asm__(".globl _start\n_start:\n xor %ebp, %ebp\n and $-16, %rsp\n call probe_main\n"
	" mov %eax, %edi\n mov $231, %eax\n syscall\n hlt\n");
#elif defined(__aarch64__)
__asm__(".globl _start\n_start:\n mov x29, #0\n bl probe_main\n mov x8, #94\n svc #0\n");
#endif
