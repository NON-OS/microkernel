/*
 * The answers of the NONOS C library that need no NONOS service, given by
 * the probe (probe_shim.c) as userland/nonos_musl/overlay/src/nonos gives
 * them. fd.c: no links, no owners, no device or fifo nodes, and the modes a
 * file can take. sock.c and unix.c: the socket families and types; a
 * Unix-domain socket has no name and carries no descriptor. sys.c: one
 * user, no parent, no process groups, no sessions, no resource counts, and
 * no wait but for one child by its pid.
 */
#include <sys/resource.h>
#include <sys/socket.h>
#include <sys/stat.h>

static int unix_fd(long fd)
{
	int domain = 0;
	socklen_t len = sizeof domain;
	return !raw(SYS_getsockopt, fd, SOL_SOCKET, SO_DOMAIN, (long)&domain, (long)&len, 0) && domain == AF_UNIX;
}

/* chmod (fd.c): the mode a file has is taken; a new one only on a regular
 * file, 0644 or 0444 with any execute bits. The layout stat fills on
 * x86_64 is the one the kernel of this host fills. */
static long chmod_as(long n, long a, long b, long c)
{
	struct stat st;
	long r = n == SYS_fchmod ? raw(SYS_fstat, a, (long)&st, 0, 0, 0, 0)
		: n == SYS_chmod ? raw(SYS_stat, a, (long)&st, 0, 0, 0, 0)
		: raw(SYS_newfstatat, a, b, (long)&st, 0, 0, 0);
	mode_t m = (n == SYS_fchmodat ? c : b) & 07777;
	if (r) return r;
	if (m == (st.st_mode & 07777)) return 0;
	if (!S_ISREG(st.st_mode) || ((m & ~0111) != 0644 && (m & ~0111) != 0444)) return say("refused ", n, -EPERM);
	return raw(n, a, b, c, 0, 0, 0);
}

/* The answer to call n where the C library has a fixed one; *fixed is 0
 * where it has none and the call goes on to this host. */
static long fixed_answer(long n, long a, long b, long c, long d, long e, long f, int *fixed)
{
	long r, me = raw(SYS_getpid, 0, 0, 0, 0, 0, 0);
	int type = b & ~(SOCK_NONBLOCK | SOCK_CLOEXEC);
	switch (n) {
	case SYS_link: case SYS_symlink: case SYS_linkat: case SYS_symlinkat:
	case SYS_chown: case SYS_lchown: case SYS_fchown: case SYS_fchownat:
	case SYS_mknod: case SYS_mknodat:
	case SYS_setuid: case SYS_setgid: case SYS_setreuid: case SYS_setregid: case SYS_setresuid:
	case SYS_setresgid: case SYS_setgroups: case SYS_setfsuid: case SYS_setfsgid:
	case SYS_setpgid: case SYS_setsid:
		return say("refused ", n, -EPERM);
	case SYS_readlink: case SYS_readlinkat:
		/* A name that is there is no link; this host may hold one. */
		r = raw(n, a, b, c, d, e, f);
		return r >= 0 ? say("refused ", n, -EINVAL) : r;
	case SYS_chmod: case SYS_fchmod: case SYS_fchmodat:
		return chmod_as(n, a, b, c);
	case SYS_socket:
		if (a == AF_UNIX) break;
		if (a != AF_INET) return say("refused ", n, -EAFNOSUPPORT);
		if (type != SOCK_STREAM && type != SOCK_DGRAM) return say("refused ", n, -ESOCKTNOSUPPORT);
		break;
	case SYS_socketpair:
		if (a == AF_UNIX) break;
		return say("refused ", n, a == AF_INET || a == AF_INET6 ? -EOPNOTSUPP : -EAFNOSUPPORT);
	case SYS_bind: case SYS_connect: case SYS_listen: case SYS_accept: case SYS_accept4:
		if (unix_fd(a)) return say("refused ", n, -EOPNOTSUPP);
		break;
	case SYS_sendmsg:
		if (unix_fd(a) && ((struct msghdr *)b)->msg_controllen) return say("refused ", n, -EOPNOTSUPP);
		break;
	case SYS_getuid: case SYS_geteuid: case SYS_getgid: case SYS_getegid:
		return 1000;
	case SYS_getresuid: case SYS_getresgid:
		*(unsigned *)a = *(unsigned *)b = *(unsigned *)c = 1000;
		return 0;
	case SYS_getgroups: case SYS_getppid:
		return 0;
	case SYS_getpgid: case SYS_getsid:
		return a == 0 || a == me ? me : -ESRCH;
	case SYS_getrusage:
		memset((void *)b, 0, sizeof(struct rusage));
		return 0;
	case SYS_wait4:
		if ((int)a <= 0) return -ECHILD;
		break;
	}
	*fixed = 0;
	return 0;
}
