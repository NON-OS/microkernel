/*
 * NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * The one vfs_pool request of the library (fd.c), shared with the calls
 * kept in files of their own so they speak the same frame.
 */
#ifndef NONOS_VFS_CALL_H
#define NONOS_VFS_CALL_H

#include <stddef.h>
#include <stdint.h>

/* fd.c calls it by the name it had while only fd.c sent requests. */
#define vfs_call __nonos_vfs_call

hidden long vfs_call(uint32_t pid, uint16_t op, const void *body, size_t blen,
                     void *out, size_t outcap);

#endif
