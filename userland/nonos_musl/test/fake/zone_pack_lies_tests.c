/*
 * A pack of zones whose head, rows or offsets lie, or that is cut short,
 * is EINVAL or EIO from __map_file, with no byte read outside it and no
 * page left mapped (src/nonos/zone_pack.c).
 */
#define _GNU_SOURCE
#include <errno.h>
#include <stdint.h>
#include <stdio.h>
#include "fake.h"
#include "fake_mem.h"
#include "map_util.h"
#include "zone_pack_fixture.h"

int zone_pack_lies(void)
{
	fake_arena_start();
	const char *city_path = "/usr/share/zoneinfo/Area/City";
	CHECK(!zone_put_pack(4, HEAD - 1, 0, 0) && zone_refused(city_path, EINVAL), "an index inside the header");
	CHECK(!zone_put_pack(4, HEAD + 1, 0, 0) && zone_refused(city_path, EINVAL), "an index of part rows");
	/* Rows of 52 bytes from 0 end where the data starts: only the header bound holds. */
	CHECK(!zone_put_pack(4, 0, 5 * ROW - HEAD - 4 * ROW, 0) && zone_refused(city_path, EINVAL), "an index in the header");
	CHECK(!zone_put_pack(4, HEAD, zone_utc_len + zone_city_len + 1, 0) && zone_refused(city_path, EINVAL), "data past the end");
	CHECK(!zone_put_pack(4, HEAD, 0, -(uint64_t)(zone_utc_len + zone_city_len + 1)) && zone_refused(city_path, EINVAL),
	      "an end before the data");
	CHECK(!zone_put_pack(ROWS - 1, HEAD, 0, 0) && zone_refused(city_path, EINVAL), "4097 rows");
	CHECK(!zone_put_pack(ROWS - 2, HEAD, 0, 0) && zone_is(city_path, zone_city, zone_city_len), "4096 rows were refused");
	CHECK(!zone_put_pack(4, HEAD, 0, 0), "the pack");
	zone_image[11] = 'x';
	CHECK(!zone_put(PACK, zone_image, HEAD + 4 * ROW + zone_utc_len + zone_city_len) && zone_refused(city_path, EINVAL), "an unended version");
	zone_image[11] = 0, zone_image[0] = 'T';
	CHECK(!zone_put(PACK, zone_image, HEAD + 4 * ROW + zone_utc_len + zone_city_len) && zone_refused(city_path, EINVAL), "another magic");
	zone_image[0] = 't';
	zone_be32(zone_image + HEAD + ROW + 40, zone_utc_len + 1);
	CHECK(!zone_put(PACK, zone_image, HEAD + 4 * ROW + zone_utc_len + zone_city_len) && zone_refused(city_path, EINVAL), "a zone past the end");
	zone_be32(zone_image + HEAD + ROW + 40, 0xffffffff), zone_be32(zone_image + HEAD + ROW + 44, 2);
	CHECK(!zone_put(PACK, zone_image, HEAD + 4 * ROW + zone_utc_len + zone_city_len) && zone_refused(city_path, EINVAL), "a start that wraps");
	return 0;
}

int zone_pack_short(void)
{
	fake_arena_start();
	const char *city_path = "/usr/share/zoneinfo/Area/City";
	CHECK(!zone_put_pack(4, HEAD, 0, 100), "the pack");
	zone_be32(zone_image + HEAD + ROW + 44, zone_city_len + 50);
	CHECK(!zone_put(PACK, zone_image, HEAD + 4 * ROW + zone_utc_len + zone_city_len) && zone_refused(city_path, EIO), "a zone past the file");
	CHECK(!zone_put(PACK, zone_image, 10) && zone_refused(city_path, EINVAL), "a zone_image shorter than its header");
	CHECK(!zone_put(PACK, zone_image, HEAD + 2 * ROW) && zone_refused("/usr/share/zoneinfo/zz", EIO), "an index cut short");
	CHECK(!zone_put_pack(4, HEAD, 0, 0), "the pack");
	fake_lie((struct fake_lie){ .op = 3, .status = -EIO, .set_status = 1 });
	CHECK(zone_refused(city_path, EIO), "a header that could not be read");
	return 0;
}
