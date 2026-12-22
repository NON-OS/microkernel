/* The pack of zones zone_pack_tests.c and zone_pack_lies_tests.c read. */
#ifndef ZONE_PACK_FIXTURE_H
#define ZONE_PACK_FIXTURE_H
#include <stddef.h>
#include <stdint.h>

#define PACK "/usr/share/zoneinfo/tzdata"
enum { HEAD = 24, ROW = 52, ROWS = 4098 };

/* Zones the check of tzif_sound.c passes, made at each pack (tzif_tests.c). */
extern unsigned char zone_utc[128], zone_city[128];
extern size_t zone_utc_len, zone_city_len;
extern unsigned char zone_image[HEAD + ROWS * ROW + 256];

const unsigned char *__map_file(const char *pathname, size_t *size);
int zone_mapped_pages(void);
long zone_put(const char *path, const unsigned char *body, long len);
void zone_be32(unsigned char *p, uint64_t v);
/* The pack of `rows` entries; the head and the first row as given. */
long zone_put_pack(long rows, uint64_t index, uint64_t data_delta, uint64_t end_delta);
int zone_is(const char *path, const unsigned char *body, size_t len);
int zone_refused(const char *path, int err);
#endif
