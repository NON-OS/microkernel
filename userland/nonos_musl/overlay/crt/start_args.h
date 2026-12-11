/*
 * NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * the argument blob of crt1.c: The bytes of MKAR, in a buffer of its own or, past
 * ARGS_INLINE, in pages mapped for them. Included by crt1.c alone.
 */

static char args_inline[ARGS_INLINE];

static char *fetch_args(long *len)
{
	long need = __nonos_trap(MK_ARGS, 0, 0, 0, 0, 0, 0);
	char *buf = args_inline;
	long cap = ARGS_INLINE;
	if (need <= 0) { *len = 0; return buf; }
	if (need > ARGS_INLINE - 1) {
		long size = (need + 1 + 4095) & ~4095L;
		long p = __nonos_trap(MK_MMAP, 0, size, 3, 0x22, -1, 0);
		if (p < 0 && p > -4096) { *len = 0; return buf; }
		buf = (char *)p;
		cap = size;
	}
	/* One byte is kept back for a NUL: the blob of the kernel separates its
	 * strings with NULs but does not end the last one, so this NUL ends it
	 * inside the buffer. MKAR copies nothing when the blob is larger than
	 * the buffer and returns the size it needed, so a length beyond what
	 * was asked for means nothing was copied: run with no arguments rather
	 * than parse a buffer the kernel never wrote. */
	long n = __nonos_trap(MK_ARGS, (long)buf, cap - 1, 0, 0, 0, 0);
	if (n < 0 || n > cap - 1) n = 0;
	buf[n] = 0;
	*len = n;
	return buf;
}
