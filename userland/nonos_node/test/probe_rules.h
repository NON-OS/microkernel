/*
 * NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * Forms of forwarded calls the NONOS C library refuses, so the probe
 * refuses them too. Each returns what the library returns, or 0 for a call
 * no rule covers. The file and function that refuses each is named; the
 * probe does not read them, so a change there is made here by hand. The
 * mmap and socket rules answer as the library does; the mprotect rule does
 * not, and says how.
 */

/* The family of a socket, asked of the host. */
static int family(long fd)
{
	int dom = 0;
	socklen_t len = sizeof dom;
	return host(SYS_getsockopt, fd, SOL_SOCKET, SO_DOMAIN, (long)&dom, (long)&len, 0) ? -1 : dom;
}

static long ruled(long n, long a, long b, long c, long d)
{
	switch (n) {
	case SYS_mmap:
		/* map_file.c: a file is mapped only private and not executable.
		 * MkMmap refuses memory that is both writable and executable
		 * (flags_refused in the kernel). */
		if (!(d & MAP_ANONYMOUS) && ((d & MAP_TYPE) != MAP_PRIVATE || (c & PROT_EXEC))) return -ENODEV;
		if ((c & PROT_WRITE) && (c & PROT_EXEC)) return -EINVAL;
		return 0;
	case SYS_mprotect:
		/* map.c __nonos_mprotect: only a range mapped PROT_NONE changes, by a
		 * fresh zeroed mapping, and any other range is ENOSYS. The probe
		 * keeps no list of PROT_NONE ranges, so this rule differs from
		 * the library both ways: a request without PROT_EXEC goes to the
		 * host for any range, and one with PROT_EXEC is refused for any. */
		return c & PROT_EXEC ? -ENOSYS : 0;
	case SYS_socket:
		/* sock.c do_socket: IPv4 TCP and UDP. unix.c unix_type: an AF_UNIX
		 * socket of protocol 0 is made, and refused when it is named
		 * (below). */
		if (a != AF_INET && a != AF_UNIX) return -EAFNOSUPPORT;
		b &= ~(SOCK_NONBLOCK | SOCK_CLOEXEC);
		if (b != SOCK_STREAM && b != SOCK_DGRAM) return -ESOCKTNOSUPPORT;
		if (c && (a == AF_UNIX || c != (b == SOCK_STREAM ? IPPROTO_TCP : IPPROTO_UDP)))
			return -EPROTONOSUPPORT;
		return 0;
	case SYS_bind: case SYS_connect: case SYS_listen: case SYS_accept: case SYS_accept4:
		/* unix.c: no Unix-domain namespace. */
		return family(a) == AF_UNIX ? -EOPNOTSUPP : 0;
	}
	return 0;
}
