/*
 * Loopback sockets as net.sockets answers them (capsule_net_sockets
 * loopback/): a stream read answered RX_EMPTY is "nothing yet", so the
 * read waits for what comes next instead of failing, and a connect to a
 * port no loopback listener holds is ECONNREFUSED. A datagram bind the
 * chosen network refuses (status 15, capsule_net_sockets bind.rs) is
 * EACCES, and a bind to port 0 stops there instead of trying another port.
 * A blocking accept or stream read with nothing waiting sleeps out the wait,
 * and so does a poll with no inbox to sleep in. A bind carries its address
 * to the service, which binds a datagram socket on 127.0.0.0/8 for loopback
 * alone, and getsockname gives that address back. sendmsg with control data,
 * IP_PKTINFO among it, is refused, so no datagram names its own source.
 */
#include <errno.h>
#include <fcntl.h>
#include <netinet/in.h>
#include <poll.h>
#include <stdio.h>
#include <string.h>
#include <sys/socket.h>
#include <sys/syscall.h>
#include "fake.h"

#define CHECK(c, ...) do { if (!(c)) { printf("  " __VA_ARGS__); printf("\n"); return 1; } } while (0)

static long stream_to(unsigned addr)
{
	struct sockaddr_in a = { .sin_family = AF_INET, .sin_port = htons(8080) };
	a.sin_addr.s_addr = htonl(addr);
	long s = sk(SYS_socket, AF_INET, SOCK_STREAM, 0, 0, 0, 0);
	if (s < 0) return s;
	long r = sk(SYS_connect, s, (long)&a, sizeof a, 0, 0, 0);
	return r < 0 ? r : s;
}

int loop_rx_empty(void)
{
	static const unsigned char hello[] = "hello";
	char buf[16];
	long s = stream_to(0x0a000001);
	CHECK(s >= 0, "socket and connect: %ld", s);
	fake_lie((struct fake_lie){ .sockets = 1, .op = 8, .status = 18, .set_status = 1,
	                            .set_body = 1, .body_len = 0 });
	fake_lie((struct fake_lie){ .sockets = 1, .op = 8, .status = 0, .set_status = 1,
	                            .set_body = 1, .body = hello, .body_len = 5 });
	long r = sk(SYS_recvfrom, s, (long)buf, sizeof buf, 0, 0, 0);
	CHECK(r == 5 && !memcmp(buf, "hello", 5), "read returned %ld after RX_EMPTY, not the 5 bytes", r);
	return 0;
}

int loop_refused(void)
{
	fake_lie((struct fake_lie){ .sockets = 1, .op = 6, .status = 19, .set_status = 1 });
	long r = stream_to(0x7f000001);
	CHECK(r == -ECONNREFUSED, "a connect to a port no listener holds returned %ld", r);
	return 0;
}

static long bind_refused(long s, uint16_t port)
{
	struct sockaddr_in a = { .sin_family = AF_INET, .sin_port = htons(port) };
	fake_lie((struct fake_lie){ .sockets = 1, .op = 3, .status = 15, .set_status = 1 });
	return sk(SYS_bind, s, (long)&a, sizeof a, 0, 0, 0);
}

int bind_route_refused(void)
{
	long s = sk(SYS_socket, AF_INET, SOCK_DGRAM, 0, 0, 0, 0);
	CHECK(s >= 0, "socket: %ld", s);
	long r = bind_refused(s, 4600);
	CHECK(r == -EACCES, "a bind the route refuses returned %ld, not EACCES", r);
	r = bind_refused(s, 0);
	CHECK(r == -EACCES, "a bind to port 0 the route refuses returned %ld, not EACCES", r);
	return 0;
}

/* A blocking accept with no connection waiting sleeps between asks, a
 * little longer each time, rather than yield; a non-blocking one is EAGAIN
 * at the first ask. */
int accept_empty_waits(void)
{
	struct sockaddr_in a = { .sin_family = AF_INET, .sin_port = htons(8081) };
	long l = sk(SYS_socket, AF_INET, SOCK_STREAM, 0, 0, 0, 0);
	CHECK(l >= 0 && !sk(SYS_bind, l, (long)&a, sizeof a, 0, 0, 0) && !sk(SYS_listen, l, 4, 0, 0, 0, 0), "listen");
	fake_accept_empty = 3;
	fake_accept_child = 9;
	fake_yields = fake_sleeps = 0;
	fake_slept_ms = 0;
	long c = sk(SYS_accept4, l, 0, 0, 0, 0, 0);
	int left = fake_accept_empty;
	fake_accept_empty = 0;
	CHECK(c >= 0, "accept once a connection came gave %ld", c);
	CHECK(left == 0, "%d empty answers left unasked", left);
	CHECK(fake_yields == 0, "the wait yielded %d times instead of sleeping", fake_yields);
	CHECK(fake_sleeps == 3 && fake_slept_ms == 1 + 2 + 3,
	      "the wait slept %d times for %lu ms, not 3 for 6", fake_sleeps, fake_slept_ms);
	CHECK(fs(SYS_fcntl, l, F_SETFL, O_NONBLOCK, 0) == 0, "F_SETFL O_NONBLOCK");
	fake_accept_empty = 2;
	fake_sleeps = 0;
	c = sk(SYS_accept4, l, 0, 0, 0, 0, 0);
	left = fake_accept_empty;
	fake_accept_empty = 0;
	fake_accept_child = 0;
	CHECK(c == -EAGAIN && left == 1 && fake_sleeps == 0,
	      "a non-blocking accept with none waiting gave %ld after %d asks", c, 2 - left);
	return 0;
}

/* A blocking stream read with nothing come yet sleeps between asks, a little
 * longer each time, rather than yield; a non-blocking one is EAGAIN at the
 * first ask. */
int recv_empty_waits(void)
{
	char buf[16];
	long s = stream_to(0x0a000001);
	CHECK(s >= 0, "socket and connect: %ld", s);
	fake_recv_empty = 3;
	fake_recv_body = "hey";
	fake_yields = fake_sleeps = 0;
	fake_slept_ms = 0;
	long r = sk(SYS_recvfrom, s, (long)buf, sizeof buf, 0, 0, 0);
	int left = fake_recv_empty;
	fake_recv_empty = 0;
	CHECK(r == 3 && !memcmp(buf, "hey", 3), "the read once bytes came gave %ld", r);
	CHECK(left == 0, "%d empty answers left unasked", left);
	CHECK(fake_yields == 0, "the wait yielded %d times instead of sleeping", fake_yields);
	CHECK(fake_sleeps == 3 && fake_slept_ms == 1 + 2 + 3,
	      "the wait slept %d times for %lu ms, not 3 for 6", fake_sleeps, fake_slept_ms);
	fake_recv_empty = 2;
	fake_sleeps = 0;
	r = sk(SYS_recvfrom, s, (long)buf, sizeof buf, MSG_DONTWAIT, 0, 0);
	left = fake_recv_empty;
	fake_recv_empty = 0;
	fake_recv_body = 0;
	CHECK(r == -EAGAIN && left == 1 && fake_sleeps == 0,
	      "a non-blocking read with nothing come gave %ld after %d asks", r, 2 - left);
	return 0;
}

/* A poll with nothing ready, on a thread whose inbox cannot be slept in,
 * sleeps a slice of at most 5 ms at a time until its timeout, rather than
 * yield in a loop. */
int poll_no_inbox_sleeps(void)
{
	fake_watch = 1;
	long s = stream_to(0x0a000001);
	CHECK(s >= 0, "socket and connect: %ld", s);
	fake_recv_from_refused = -ENOENT;
	fake_yields = fake_sleeps = 0;
	fake_slept_ms = 0;
	struct pollfd p = { s, POLLIN, 0 };
	long r = sk(SYS_poll, (long)&p, 1, 40, 0, 0, 0);
	fake_recv_from_refused = 0;
	fake_watch = 0;
	CHECK(r == 0, "a poll with nothing ready gave %ld", r);
	CHECK(fake_yields == 0, "the wait yielded %d times", fake_yields);
	CHECK(fake_sleeps >= 4, "the 40 ms wait slept only %d times", fake_sleeps);
	CHECK(fake_slept_ms <= (unsigned long)fake_sleeps * 5, "a sleep past the 5 ms slice: %lu ms in %d",
	      fake_slept_ms, fake_sleeps);
	return 0;
}

int bind_names_its_address(void)
{
	struct sockaddr_in a = { .sin_family = AF_INET, .sin_port = htons(5000) }, got;
	socklen_t len = sizeof got;
	a.sin_addr.s_addr = htonl(0x7f000001);
	long s = sk(SYS_socket, AF_INET, SOCK_DGRAM, 0, 0, 0, 0);
	CHECK(s >= 0, "socket: %ld", s);
	memset(fake_last_bind_ip, 0xee, 4);
	long r = sk(SYS_bind, s, (long)&a, sizeof a, 0, 0, 0);
	CHECK(r == 0, "bind: %ld", r);
	CHECK(!memcmp(fake_last_bind_ip, "\x7f\0\0\x01", 4), "the bind carried %d.%d.%d.%d, not 127.0.0.1",
	      fake_last_bind_ip[0], fake_last_bind_ip[1], fake_last_bind_ip[2], fake_last_bind_ip[3]);
	r = sk(SYS_getsockname, s, (long)&got, (long)&len, 0, 0, 0);
	CHECK(r == 0 && got.sin_addr.s_addr == htonl(0x7f000001) && got.sin_port == htons(5000),
	      "getsockname: %ld, %08x:%u", r, (unsigned)ntohl(got.sin_addr.s_addr), ntohs(got.sin_port));
	/* An implicit bind, before a send, is to any address. */
	long c = sk(SYS_socket, AF_INET, SOCK_DGRAM, 0, 0, 0, 0);
	CHECK(c >= 0, "socket: %ld", c);
	memset(fake_last_bind_ip, 0xee, 4);
	a.sin_addr.s_addr = htonl(0x0a000001);
	r = sk(SYS_sendto, c, (long)"x", 1, 0, (long)&a, sizeof a);
	CHECK(r == 1, "sendto: %ld", r);
	CHECK(!memcmp(fake_last_bind_ip, "\0\0\0\0", 4), "the implicit bind was not to any address");
	return 0;
}

int sendmsg_control_refused(void)
{
	struct sockaddr_in a = { .sin_family = AF_INET, .sin_port = htons(5000) };
	a.sin_addr.s_addr = htonl(0x7f000001);
	char ctl[64] = {0};
	struct iovec v = { .iov_base = "x", .iov_len = 1 };
	struct msghdr m = { .msg_name = &a, .msg_namelen = sizeof a, .msg_iov = &v, .msg_iovlen = 1,
	                    .msg_control = ctl, .msg_controllen = sizeof ctl };
	long s = sk(SYS_socket, AF_INET, SOCK_DGRAM, 0, 0, 0, 0);
	CHECK(s >= 0, "socket: %ld", s);
	long sends = fake_sends;
	long r = sk(SYS_sendmsg, s, (long)&m, 0, 0, 0, 0);
	CHECK(r == -EOPNOTSUPP, "sendmsg with control data returned %ld", r);
	CHECK(fake_sends == sends, "a datagram went out");
	return 0;
}
