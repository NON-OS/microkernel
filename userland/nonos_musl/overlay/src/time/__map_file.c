/*
 * NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * In place of the shared mapping of musl, which the library refuses: a
 * copy of the whole file (src/nonos/map_whole.c), freed the same way. A
 * zone musl would read outside of is refused (src/nonos/tzif_sound.c).
 */
#include <errno.h>
#include <string.h>
#include <sys/mman.h>
#include <sys/syscall.h>
#include "../nonos/nonos.h"
#include "../nonos/map_whole.h"

const unsigned char *__map_file(const char *pathname, size_t *size)
{
	long r = __nonos_map_whole(pathname, size);
	if (r < 0 && r > -4096) {
		errno = (int)-r;
		return 0;
	}
	const unsigned char *map = (const unsigned char *)r;
	if (*size >= 4 && !memcmp(map, "TZif", 4) && !__nonos_tzif_sound(map, *size)) {
		__nonos_syscall(SYS_munmap, r, (long)*size, 0, 0, 0, 0);
		errno = EINVAL;
		return 0;
	}
	return map;
}
