/*
 * NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * The whole-file copy that stands in for the shared mapping of
 * __map_file (map_whole.c), and the pack of time zones it falls back to
 * (zone_pack.c). Each returns the address of the copy or a negative errno;
 * the copy is read-only and freed with munmap of the size it wrote. A zone
 * is checked before musl reads it (tzif_sound.c).
 */
#ifndef MAP_WHOLE_H
#define MAP_WHOLE_H
#include <stddef.h>
#include <stdint.h>

long __nonos_map_whole(const char *path, size_t *size);
long __nonos_map_copy(long fd, uint64_t off, uint64_t len, size_t *size);
long __nonos_zone_from_pack(const char *name, size_t *size);
int __nonos_tzif_sound(const unsigned char *z, size_t size);

#endif
