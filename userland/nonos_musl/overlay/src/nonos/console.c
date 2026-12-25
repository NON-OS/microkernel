/*
 * NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * A write to stdout (MkStdoutWrite), in the chunks the kernel takes. A
 * child whose parent reads its output (route Pipe, process::stdio_route)
 * is answered EAGAIN while that output is full and EPIPE once the parent
 * has gone: the first is waited out, as a write to a full Linux pipe
 * blocks, unless the descriptor is non-blocking, and the second is a
 * broken pipe, as pipe.c answers one. Every other refusal is EIO.
 */
#include <errno.h>
#include "nonos.h"
#include "fd.h"

#define MSOW_CHUNK 240

hidden long __nonos_console_write(const void *buf, size_t len, int nonblock)
{
	const unsigned char *p = buf;
	size_t done = 0;
	unsigned long ms = 1;
	while (done < len) {
		size_t n = len - done > MSOW_CHUNK ? MSOW_CHUNK : len - done;
		long r = __nonos_trap(MK_STDOUT_WRITE, (long)(p + done), n, 0, 0, 0, 0);
		/* A full output is slept out, 1 ms more each time up to 10, so the
		 * reader gets the core even when nothing else is runnable. */
		if (r == -EAGAIN && !nonblock) {
			__nonos_sleep_ms(ms);
			if (ms < 10) ms++;
			continue;
		}
		if (r < 0) return done ? (long)done : r == -EAGAIN || r == -EPIPE ? r : -EIO;
		done += n;
	}
	return done;
}
