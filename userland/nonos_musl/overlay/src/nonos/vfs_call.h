/*
 * NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * The one vfs_pool request of the library (fd.c), shared with the calls
 * kept in files of their own so they speak the same frame. The upper half
 * of op is the flags word of the request header (abi/services.toml [vfs],
 * vfs.request_flags), so every request that sets none is sent as before.
 */
#ifndef NONOS_VFS_CALL_H
#define NONOS_VFS_CALL_H

#include <stddef.h>
#include <stdint.h>

/* fd.c calls it by the name it had while only fd.c sent requests. */
#define vfs_call __nonos_vfs_call

/* NOFOLLOW: STAT shows a link at the last component, not what it names. */
#define VFS_REQ_NOFOLLOW (1u << 16)

hidden long vfs_call(uint32_t pid, uint32_t op, const void *body, size_t blen,
                     void *out, size_t outcap);

#endif
