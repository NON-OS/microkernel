/*
 * The check of a zone before musl reads it (src/nonos/tzif_sound.c): a
 * zone whose counts hold is sound, and one whose header, transition types,
 * names would send the reader of musl outside it is not (its rule:
 * tzif_rule_tests.c). Each is
 * judged in a heap buffer of exactly its size, so a read past its end is an
 * AddressSanitizer error. Through __map_file a zone that is not sound is
 * EINVAL and unmapped, and a file that is not a zone is not judged.
 */
#define _GNU_SOURCE
#include <errno.h>
#include <stdio.h>
#include <string.h>
#include <sys/syscall.h>
#include "fake.h"
#include "fake_mem.h"
#include "map_util.h"
#include <stdlib.h>
#include "../../overlay/src/nonos/map_whole.h"

const unsigned char *__map_file(const char *pathname, size_t *size);
int zone_mapped_pages(void);
long zone_put(const char *path, const unsigned char *body, long len);
size_t tzif_make(unsigned char *out, const char *abbr);

/* Where tzif_make puts what the tests change: the counts of the second
 * header, the transition index, the name index of the type, the names. */
enum { TIMES = 44 + 32, TYPES = 44 + 36, CHARS = 44 + 40, INDEX = 88 + 8, NAME_AT = INDEX + 1 + 5, NAMES = INDEX + 7 };

static void put32(unsigned char *p, uint32_t v)
{
	p[0] = (unsigned char)(v >> 24), p[1] = (unsigned char)(v >> 16), p[2] = (unsigned char)(v >> 8), p[3] = (unsigned char)v;
}

/* A version 2 zone with one transition, one type named abbr, and the rule
 * "abbr0" after it. The transition time is not 0, so a reader that took
 * times 4 bytes wide would see its low half as the index. */
size_t tzif_make(unsigned char *out, const char *abbr)
{
	size_t l = strlen(abbr) + 1;
	memset(out, 0, NAMES);
	memcpy(out, "TZif2", 5), memcpy(out + 44, "TZif2", 5);
	put32(out + TIMES, 1), put32(out + TYPES, 1), put32(out + CHARS, (uint32_t)l);
	put32(out + 88 + 4, 0x12345678);
	memcpy(out + NAMES, abbr, l);
	return NAMES + l + (size_t)sprintf((char *)out + NAMES + l, "\n%s0\n", abbr);
}

static unsigned char zone[256];

/* Whether the zone is sound, judged in a heap buffer of exactly len bytes. */
int tzif_sound_at(const unsigned char *zone, size_t len);

int tzif_sound_at(const unsigned char *zone, size_t len)
{
	unsigned char *z = malloc(len);
	memcpy(z, zone, len);
	int r = __nonos_tzif_sound(z, len);
	free(z);
	return r;
}

static int sound(size_t len)
{
	return tzif_sound_at(zone, len);
}

int tzif_sound_passes(void)
{
	size_t n = tzif_make(zone, "PST");
	CHECK(sound(n), "a sound zone was refused");
	CHECK(sound(n - 6), "a zone with no rule was refused");
	zone[4] = '1', memcpy(zone + 20, zone + 44 + 20, 24);
	memset(zone + 44, 0, 11), memcpy(zone + 55, "PST", 4);
	CHECK(sound(44 + 4 + 1 + 6 + 4), "a version 1 zone was refused");
	return 0;
}

int tzif_bounds(void)
{
	size_t n = tzif_make(zone, "PST");
	CHECK(!sound(43), "a header cut short");
	CHECK(!sound(NAMES + 2), "names cut short");
	put32(zone + 40, 200);
	CHECK(!sound(n), "a first block past the end");
	n = tzif_make(zone, "PST");
	put32(zone + TIMES, 0), put32(zone + TYPES, 0);
	CHECK(!sound(n), "a zone of no types");
	n = tzif_make(zone, "PST");
	zone[INDEX] = 1;
	CHECK(!sound(n), "a transition to a type past the last");
	n = tzif_make(zone, "PST");
	zone[NAME_AT] = 4;
	CHECK(!sound(n), "a name past the names");
	zone[NAME_AT] = 3;
	CHECK(sound(n), "the last name was refused");
	n = tzif_make(zone, "PST");
	zone[NAMES + 3] = 'X';
	CHECK(!sound(n), "names with no NUL at their end");
	return 0;
}

int tzif_through_map_file(void)
{
	fake_arena_start();
	size_t n = tzif_make(zone, "PST"), size = 0;
	CHECK(!zone_put("/z", zone, (long)n), "the zone");
	const unsigned char *p = __map_file("/z", &size);
	CHECK(p && size == n, "a sound zone did not come back");
	__nonos_syscall(SYS_munmap, (long)p, (long)size, 0, 0, 0, 0);
	zone[INDEX] = 1;
	errno = 0;
	CHECK(!zone_put("/z", zone, (long)n) && !__map_file("/z", &size) && errno == EINVAL, "an unsound zone: errno %d", errno);
	CHECK(!zone_mapped_pages(), "the unsound zone stayed mapped");
	memcpy(zone, "Not a zone", 10);
	CHECK(!zone_put("/z", zone, 20) && __map_file("/z", &size) && size == 20, "a file that is no zone was judged");
	return 0;
}
