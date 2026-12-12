/* libFuzzer target: the Terminal's input and settings. The input is the
 * console (which of fd 0-2 are terminals, and what the Terminal sends, a
 * piece per read), then a run of steps: set the settings (TCSETS, TCSETSW,
 * TCSETSF) with chosen iflag and lflag words, read stdin, read the settings
 * back, flush, and the same on a dup of stdin. Under ASan and UBSan any
 * memory error is a crash; so is a read that returns more than asked, 0
 * (end of file) from a terminal that is only waiting, bytes the iflag in
 * force forbids, settings that read back other than they were set, or a
 * dup of the terminal that does not answer as one.
 *
 *     clang -g -O1 -fsanitize=fuzzer,address,undefined -fno-sanitize-recover=all \
 *         -include shim.h -Iinclude -I. ../../overlay/src/nonos/fd.c \
 *         ../../overlay/src/nonos/sock.c ../../overlay/src/nonos/pipe.c \
 *         ../../overlay/src/nonos/unix.c ../../overlay/src/nonos/poll.c \
 *         ../../overlay/src/nonos/spawn.c ../../overlay/src/nonos/locks.c fake.c fake_mem.c fuzz_console.c -lpthread -o fuzz_console
 *     ./fuzz_console -max_total_time=3600 -timeout=10 corpus/
 *
 * The library's settings are process-wide and outlive an input, so a run
 * starts from the mode the previous input left; the target reads it with
 * TCGETS instead of assuming the defaults. The ISTRIP and CR/NL checks are
 * made only when fd 0 is a terminal and TCGETS answered. What the Terminal
 * is sent (?7727, ?7728) is checked by tests.c, not here. */
#include <errno.h>
#include <fcntl.h>
#include <stdint.h>
#include <stdlib.h>
#include <string.h>
#include <sys/ioctl.h>
#include <sys/syscall.h>
#include <termios.h>
#include "fake.h"

long fs(long n, long a, long b, long c, long d)
{ int h = 0; return __nonos_file_syscall(n, a, b, c, d, 0, 0, &h); }

struct kmode { uint32_t iflag, oflag, cflag, lflag; uint8_t line, cc[19]; };

static uint32_t rd32(const uint8_t *p) { uint32_t v; memcpy(&v, p, 4); return v; }

static void check_read(long r, size_t want, const unsigned char *buf, uint32_t iflag)
{
	if (r == 0) abort();                       /* EOF from a waiting terminal */
	if (r < 0) { if (r != -EAGAIN) abort(); return; }
	if ((size_t)r > want) abort();
	for (long i = 0; i < r; i++) {
		if ((iflag & ISTRIP) && buf[i] >= 0x80) abort();
		/* A CR left in the output can only have come from INLCR. */
		if (buf[i] == '\r' && (iflag & (IGNCR | ICRNL)) && !(iflag & INLCR)) abort();
		/* A NL left can only be an original one or a mapped CR. */
		if (buf[i] == '\n' && (iflag & INLCR) && !(iflag & ICRNL)) abort();
	}
}

int LLVMFuzzerTestOneInput(const uint8_t *d, size_t n)
{
	if (n < 3) return 0;
	fake_reset();
	int tty = d[0] & 7;
	size_t len = d[1] | (size_t)d[2] << 8;
	size_t at = 3;
	if (len > n - at) len = n - at;
	fake_console(tty, (const char *)d + at, len);
	at += len;

	fs(SYS_fcntl, 0, F_SETFL, O_NONBLOCK, 0);
	struct kmode m, back;
	int known = fs(SYS_ioctl, 0, TCGETS, (long)&m, 0) == 0;
	long dupfd = -1;

	while (at < n) {
		uint8_t step = d[at++];
		switch (step % 6) {
		case 0: case 1: {                          /* set */
			if (n - at < 8) return 0;
			struct kmode want;
			if (!known) memset(&want, 0, sizeof want); else want = m;
			want.iflag = rd32(d + at);
			want.lflag = rd32(d + at + 4);
			at += 8;
			static const unsigned long req[3] = { TCSETS, TCSETSW, TCSETSF };
			long r = fs(SYS_ioctl, 0, req[(step >> 3) % 3], (long)&want, 0);
			if (r == 0) { m = want; known = 1; }
			else if (r != -EIO && r != -ENOTTY) abort();
			break;
		}
		case 2: {                                  /* read */
			unsigned char buf[300];
			size_t want = 1 + (step >> 3) * 9;       /* 1 .. 280 */
			long r = fs(SYS_read, 0, (long)buf, want, 0);
			if (known) check_read(r, want, buf, m.iflag);
			else if (r > (long)want) abort();
			break;
		}
		case 3: {                                  /* read back */
			long r = fs(SYS_ioctl, 0, TCGETS, (long)&back, 0);
			if (r == 0 && known && (back.iflag != m.iflag || back.lflag != m.lflag)) abort();
			break;
		}
		case 4: {                                  /* flush */
			static const long how[4] = { TCIFLUSH, TCOFLUSH, TCIOFLUSH, 7 };
			long r = fs(SYS_ioctl, 0, TCFLSH, how[(step >> 3) & 3], 0);
			if (((step >> 3) & 3) == 3 && r == 0) abort();   /* a bad queue is EINVAL */
			break;
		}
		case 5: {                                  /* the same through a dup */
			if (dupfd < 0) dupfd = fs(SYS_dup, 0, 0, 0, 0);
			if (dupfd >= 0) {
				/* A dup is the same terminal: it answers, and alike. */
				long r = fs(SYS_ioctl, dupfd, TCGETS, (long)&back, 0);
				if (known && r != 0) abort();
				if (r == 0 && known && back.iflag != m.iflag) abort();
			}
			break;
		}
		}
	}
	if (dupfd >= 0) fs(SYS_close, dupfd, 0, 0, 0);
	return 0;
}
