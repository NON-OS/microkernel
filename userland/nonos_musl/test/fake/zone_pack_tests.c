/*
 * A zone out of the pack of zones (src/nonos/zone_pack.c), through
 * __map_file as __tz.c of musl asks it: a zone file in the store comes
 * first, a zone the pack names comes back whole, links share a body, and
 * a name it lacks is ENOENT. A pack that lies is in
 * zone_pack_lies_tests.c.
 */
#define _GNU_SOURCE
#include <errno.h>
#include <stdio.h>
#include <string.h>
#include <fcntl.h>
#include <sys/syscall.h>
#include "fake.h"
#include "fake_mem.h"
#include "map_util.h"
#include "../../overlay/src/nonos/map_whole.h"
#include "zone_pack_fixture.h"

size_t tzif_make(unsigned char *out, const char *abbr);

/* Rows: UTC, Area/City, Area/Link (the body of Area/City), zz, then
 * rows of no name. */
static const char *const names[] = { "UTC", "Area/City", "Area/Link", "zz" };
unsigned char zone_utc[128], zone_city[128];
size_t zone_utc_len, zone_city_len;
unsigned char zone_image[HEAD + ROWS * ROW + 256];

void zone_be32(unsigned char *p, uint64_t v)
{
	p[0] = (unsigned char)(v >> 24), p[1] = (unsigned char)(v >> 16), p[2] = (unsigned char)(v >> 8), p[3] = (unsigned char)v;
}

long zone_put_pack(long rows, uint64_t index, uint64_t data_delta, uint64_t end_delta)
{
	zone_utc_len = tzif_make(zone_utc, "UTC"), zone_city_len = tzif_make(zone_city, "CTY");
	memset(zone_image, 0, sizeof zone_image);
	memcpy(zone_image, "tzdata2026d", 11);
	uint64_t data = HEAD + (uint64_t)rows * ROW, end = data + zone_utc_len + zone_city_len;
	zone_be32(zone_image + 12, index), zone_be32(zone_image + 16, data + data_delta), zone_be32(zone_image + 20, end + end_delta);
	for (long i = 0; i < 4; i++) {
		unsigned char *row = zone_image + HEAD + i * ROW;
		memcpy(row, names[i], strlen(names[i]));
		zone_be32(row + 40, i ? zone_utc_len : 0), zone_be32(row + 44, i ? zone_city_len : zone_utc_len);
	}
	memcpy(zone_image + data, zone_utc, zone_utc_len), memcpy(zone_image + data + zone_utc_len, zone_city, zone_city_len);
	return zone_put(PACK, zone_image, (long)end);
}

int zone_is(const char *path, const unsigned char *body, size_t len)
{
	size_t size = 0;
	const unsigned char *p = __map_file(path, &size);
	int same = p && size == len && !memcmp(p, body, len);
	if (p) __nonos_syscall(SYS_munmap, (long)p, (long)size, 0, 0, 0, 0);
	return same;
}

int zone_refused(const char *path, int err)
{
	size_t size = 0;
	errno = 0;
	return !__map_file(path, &size) && errno == err && !zone_mapped_pages();
}

int zone_pack_found(void)
{
	fake_arena_start();
	CHECK(!zone_put_pack(4, HEAD, 0, 0), "the pack");
	CHECK(zone_is("/usr/share/zoneinfo/UTC", zone_utc, zone_utc_len), "UTC is not its body");
	CHECK(zone_is("/usr/share/zoneinfo/Area/City", zone_city, zone_city_len), "Area/City is not its body");
	CHECK(zone_is("/usr/share/zoneinfo/Area/Link", zone_city, zone_city_len), "the link is not the body of Area/City");
	CHECK(!zone_put("/usr/share/zoneinfo/Area/City", zone_utc, zone_utc_len), "the zone file");
	CHECK(zone_is("/usr/share/zoneinfo/Area/City", zone_city, zone_city_len), "a file a process made stood in for a sealed zone");
	CHECK(!zone_put("/usr/share/zoneinfo/Area/Other", zone_utc, zone_utc_len), "a zone file the zone_image lacks");
	CHECK(zone_is("/usr/share/zoneinfo/Area/Other", zone_utc, zone_utc_len), "a zone the zone_image lacks was not read from its file");
	CHECK(!zone_mapped_pages(), "a zone stayed mapped");
	return 0;
}

/* The descriptor the next open takes, which a pack left open would move. */
static long next_fd(void)
{
	long fd = __nonos_syscall(SYS_openat, AT_FDCWD, (long)PACK, O_RDONLY, 0, 0, 0);
	__nonos_syscall(SYS_close, fd, 0, 0, 0, 0, 0);
	return fd;
}

int zone_pack_closed(void)
{
	fake_arena_start();
	CHECK(!zone_put_pack(4, HEAD, 0, 0), "the pack");
	long before = next_fd();
	CHECK(zone_is("/usr/share/zoneinfo/UTC", zone_utc, zone_utc_len) && next_fd() == before, "a zone found left the zone_image open");
	CHECK(zone_refused("/usr/share/zoneinfo/Nowhere", ENOENT) && next_fd() == before, "a zone missed left the zone_image open");
	CHECK(!zone_put_pack(4, HEAD - 1, 0, 0) && zone_refused("/usr/share/zoneinfo/UTC", EINVAL) && next_fd() == before,
	      "a refused zone_image was left open");
	return 0;
}

int zone_pack_missing(void)
{
	fake_arena_start();
	CHECK(!zone_put_pack(4, HEAD, 0, 0), "the pack");
	CHECK(zone_refused("/usr/share/zoneinfo/Area/Cit", ENOENT), "a prefix of a name was found");
	CHECK(zone_refused("/usr/share/zoneinfo/Nowhere", ENOENT), "a name not in the zone_image was found");
	size_t size = 0;
	CHECK(!zone_put_pack(5, HEAD, 0, 0) && __nonos_zone_from_pack("", &size) == -ENOENT, "the empty name was found");
	char full[41] = { 0 };
	memset(full, 'L', 40), memset(zone_image + HEAD + 4 * ROW, 'L', 40);
	CHECK(!zone_put(PACK, zone_image, HEAD + 5 * ROW + zone_utc_len + zone_city_len) && __nonos_zone_from_pack(full, &size) == -ENOENT,
	      "a name of 40 bytes was found");
	CHECK(zone_refused("/usr/share/zoneinfo/Area/City/Longer/Than/Forty/Bytes/Of/Name", ENOENT), "a long name");
	CHECK(zone_refused("/not/under/zoneinfo/zz", ENOENT), "a path outside the zone directory read the pack");
	return 0;
}
