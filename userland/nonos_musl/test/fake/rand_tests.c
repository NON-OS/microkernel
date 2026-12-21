/*
 * arc4random of the C library (overlay/src/nonos/arc4random.c), built
 * with getrandom renamed to the fake below (run.sh): a buffer filled from
 * short answers and an EINTR in their order, errno left as the caller had
 * it, the draw that would bias arc4random_uniform taken again, a bound
 * under 2 answered 0, and a refused random source ending the process.
 */
#define _GNU_SOURCE
#include <errno.h>
#include <signal.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/types.h>
#include <sys/wait.h>
#include <unistd.h>

#define CHECK(c, ...) do { if (!(c)) { printf("  " __VA_ARGS__); printf("\n"); return 1; } } while (0)

uint32_t arc4random_uniform(uint32_t);
void arc4random_buf(void *, size_t);

/* Each answer: a refusal (errno, or 0 for bytes), then the most bytes it
 * gives; the bytes count on from 1 across answers. */
static struct { int err; size_t most; } plan[8];
static int planned, asked;
static unsigned char next_byte;
static const uint32_t *words;

ssize_t fake_getrandom(void *buf, size_t len, unsigned flags)
{
	(void)flags;
	if (words) {
		memcpy(buf, words++, len < 4 ? len : 4);
		return len < 4 ? (ssize_t)len : 4;
	}
	if (asked >= planned) { errno = ENOSYS; return -1; }
	int at = asked++;
	if (plan[at].err) { errno = plan[at].err; return -1; }
	size_t n = len < plan[at].most ? len : plan[at].most;
	for (size_t i = 0; i < n; i++) ((unsigned char *)buf)[i] = ++next_byte;
	return (ssize_t)n;
}

static int rand_fills(void)
{
	plan[0].most = 3; plan[1].err = EINTR; plan[2].most = 2; plan[3].most = 64;
	planned = 4;
	unsigned char got[16];
	errno = 77;
	arc4random_buf(got, sizeof got);
	for (int i = 0; i < 16; i++) CHECK(got[i] == i + 1, "byte %d is %d, not %d", i, got[i], i + 1);
	CHECK(asked == 4, "%d answers asked, not 4", asked);
	CHECK(errno == 77, "errno came back %d, not the 77 the caller had", errno);
	return 0;
}

static int rand_uniform(void)
{
	/* For a bound of 3, 2^32 mod 3 is 1: 0 is drawn again, 5 gives 2. */
	static const uint32_t draws[] = { 0, 5 };
	words = draws;
	uint32_t r = arc4random_uniform(3);
	CHECK(r == 2, "uniform(3) gave %u, not 2 from the second draw", r);
	CHECK(arc4random_uniform(0) == 0 && arc4random_uniform(1) == 0, "a bound under 2 gave other than 0");
	return 0;
}

static int rand_refused(void)
{
	pid_t child = fork();
	if (child == 0) {
		unsigned char got[4];
		arc4random_buf(got, sizeof got);
		_exit(0);
	}
	int status = 0;
	CHECK(child > 0 && waitpid(child, &status, 0) == child, "no child to wait on");
	CHECK(WIFSIGNALED(status) && WTERMSIG(status) == SIGABRT,
	      "a refused random source returned (status %#x), not an abort", status);
	return 0;
}

static const struct { const char *name; int (*fn)(void); } tests[] = {
	{ "rand_fills", rand_fills },
	{ "rand_uniform", rand_uniform },
	{ "rand_refused", rand_refused },
	{ 0, 0 },
};

int main(int argc, char **argv)
{
	for (int i = 0; tests[i].name; i++) {
		if (argc < 2 || strcmp(argv[1], tests[i].name)) continue;
		int r = tests[i].fn();
		printf("%s %s\n", r ? "FAIL" : "PASS", tests[i].name);
		return r;
	}
	return 2;
}
