#include <sys/socket.h>
#include <netinet/in.h>
#include <netdb.h>
#include <net/if.h>
#include <arpa/inet.h>
#include <ctype.h>
#include <stdlib.h>
#include <string.h>
#include <strings.h>
#include <fcntl.h>
#include <unistd.h>
#include <pthread.h>
#include <errno.h>
#include <resolv.h>
#include "lookup.h"
#include "stdio_impl.h"
#include "syscall.h"

static int is_valid_hostname(const char *host)
{
	const unsigned char *s;
	if (strnlen(host, 255)-1 >= 254 || mbstowcs(0, host, 0) == -1) return 0;
	for (s=(void *)host; *s>=0x80 || *s=='.' || *s=='-' || isalnum(*s); s++);
	return !*s;
}

static int name_from_null(struct address buf[static 2], const char *name, int family, int flags)
{
	int cnt = 0;
	if (name) return 0;
	if (flags & AI_PASSIVE) {
		if (family != AF_INET6)
			buf[cnt++] = (struct address){ .family = AF_INET };
		if (family != AF_INET)
			buf[cnt++] = (struct address){ .family = AF_INET6 };
	} else {
		if (family != AF_INET6)
			buf[cnt++] = (struct address){ .family = AF_INET, .addr = { 127,0,0,1 } };
		if (family != AF_INET)
			buf[cnt++] = (struct address){ .family = AF_INET6, .addr = { [15] = 1 } };
	}
	return cnt;
}

static int name_from_numeric(struct address buf[static 1], const char *name, int family)
{
	return __lookup_ipliteral(buf, name, family);
}

static int name_from_hosts(struct address buf[static MAXADDRS], char canon[static 256], const char *name, int family)
{
	char line[512];
	size_t l = strlen(name);
	int cnt = 0, badfam = 0, have_canon = 0;
	unsigned char _buf[1032];
	FILE _f, *f = __fopen_rb_ca("/etc/hosts", &_f, _buf, sizeof _buf);
	if (!f) switch (errno) {
	case ENOENT:
	case ENOTDIR:
	case EACCES:
		return 0;
	default:
		return EAI_SYSTEM;
	}
	while (fgets(line, sizeof line, f) && cnt < MAXADDRS) {
		char *p, *z;

		if ((p=strchr(line, '#'))) *p++='\n', *p=0;
		for(p=line+1; (p=strstr(p, name)) &&
			(!isspace(p[-1]) || !isspace(p[l])); p++);
		if (!p) continue;

		/* Isolate IP address to parse */
		for (p=line; *p && !isspace(*p); p++);
		*p++ = 0;
		switch (name_from_numeric(buf+cnt, line, family)) {
		case 1:
			cnt++;
			break;
		case 0:
			continue;
		default:
			badfam = EAI_NODATA;
			break;
		}

		if (have_canon) continue;

		/* Extract first name as canonical name */
		for (; *p && isspace(*p); p++);
		for (z=p; *z && !isspace(*z); z++);
		*z = 0;
		if (is_valid_hostname(p)) {
			have_canon = 1;
			memcpy(canon, p, z-p+1);
		}
	}
	__fclose_ca(f);
	return cnt ? cnt : badfam;
}

struct dpc_ctx {
	struct address *addrs;
	char *canon;
	int cnt;
	int rrtype;
};

#define RR_A 1
#define RR_CNAME 5
#define RR_AAAA 28

#define ABUF_SIZE 4800

/*
 * NONOS: a name is resolved by net.dns (abi/services.toml [dns]), never by
 * queries this library sends itself, so the system choice of network
 * decides how a lookup leaves the machine. /etc/resolv.conf is not read:
 * there are no search domains and no nameservers of the program.
 * net.dns answers one address per type; an unspecified family asks for both.
 */
#include "../nonos/nonos.h"

#define DNS_MAGIC 0x4E444E53u
#define DNS_HDR 20
enum { OP_RESOLVE_A = 2, OP_RESOLVE_AAAA = 3 };
/* Two services answer to net.dns, with codes that differ: net.core (the
 * standard image: A only, every failed lookup SERVFAIL 10, no NXDOMAIN) and
 * capsule_net_dns (the legacy split stack: A and AAAA, NXDOMAIN 7, SERVFAIL
 * 8, PERM 10). abi/services.toml has both. 10 is EAI_FAIL for either: a
 * refusal, or a failure that may be a name that does not exist. */
enum { D_OK = 0, D_BAD_OP = 3, D_TIMEOUT = 6, D_NXDOMAIN = 7, D_SERVFAIL = 8,
       D_NAME_INVALID = 9, D_FAILED = 10, D_NO_LEASE = 11, D_NOT_DIRECT = 12 };
/* A lookup of a type the service does not answer (net.core has no AAAA):
 * no record of that type, not a failure of the name. */
#define NO_SUCH_TYPE (-1000)
/* The chosen network is not Direct, so nothing is resolved in the clear: the
 * name is given an address of this process (nonos/names.c), which a
 * connect sends to net.sockets by name, and the exit resolves it. */
#define OFF_DIRECT (-1001)

static uint32_t dns_port;

/* 0 with the address, or the getaddrinfo error this answer means. */
static int net_dns(uint16_t op, const char *name, size_t l, unsigned char *addr, size_t alen)
{
	unsigned char tx[DNS_HDR + 255], rx[DNS_HDR + 16];
	uint32_t magic = DNS_MAGIC, zero = 0, plen = l;
	uint16_t ver = 1, status;
	long n;
	uint32_t port = __atomic_load_n(&dns_port, __ATOMIC_ACQUIRE);
	if (!port) {
		if (__nonos_service_port("net.dns", &port)) return EAI_AGAIN;
		__atomic_store_n(&dns_port, port, __ATOMIC_RELEASE);
	}
	memcpy(tx, &magic, 4);
	memcpy(tx + 4, &ver, 2);
	memcpy(tx + 6, &op, 2);
	memcpy(tx + 8, &zero, 4);
	memcpy(tx + 12, &zero, 4);
	memcpy(tx + 16, &plen, 4);
	memcpy(tx + DNS_HDR, name, l);
	n = __nonos_ipc_call(port, tx, DNS_HDR + l, rx, sizeof rx, 0);
	if (n < DNS_HDR) { __atomic_store_n(&dns_port, 0, __ATOMIC_RELEASE); return EAI_AGAIN; }
	memcpy(&status, rx + 8, 2);
	switch (status) {
	case D_OK:
		if ((size_t)n < DNS_HDR + alen) return EAI_FAIL;
		memcpy(addr, rx + DNS_HDR, alen);
		return 0;
	case D_NXDOMAIN: case D_NAME_INVALID: return EAI_NONAME;
	case D_TIMEOUT: case D_SERVFAIL: return EAI_AGAIN;
	case D_NO_LEASE: return EAI_AGAIN;            /* no network address yet */
	case D_BAD_OP: return NO_SUCH_TYPE;
	case D_NOT_DIRECT: return OFF_DIRECT;
	default: return EAI_FAIL;     /* 10, an unknown code */
	}
}

/* "localhost" and every name under it are the loopback address (RFC 6761),
 * whether or not /etc/hosts says so; a hosts file is read first and wins. */
static int name_from_localhost(struct address buf[static MAXADDRS], char canon[static 256], const char *name, int family)
{
	size_t l = strlen(name), cnt = 0;
	if (l && name[l-1] == '.') l--;
	if (l < 9 || strncasecmp(name + l - 9, "localhost", 9) || (l > 9 && name[l-10] != '.'))
		return 0;
	if (family != AF_INET) {
		buf[cnt] = (struct address){ .family = AF_INET6, .scopeid = 0 };
		memset(buf[cnt].addr, 0, 16);
		buf[cnt++].addr[15] = 1;
	}
	if (family != AF_INET6) {
		buf[cnt] = (struct address){ .family = AF_INET };
		memcpy(buf[cnt++].addr, "\x7f\0\0\1", 4);
	}
	memcpy(canon, name, l);
	canon[l] = 0;
	return cnt;
}

static int name_from_dns_search(struct address buf[static MAXADDRS], char canon[static 256], const char *name, int family)
{
	size_t l = strlen(name);
	int cnt = 0, err4 = EAI_NONAME, err6 = EAI_NONAME;

	/* A trailing dot asks for the global name, which is the only kind
	 * there is here; more than one is not a name. */
	if (l && name[l-1] == '.') l--;
	if (!l || name[l-1] == '.') return EAI_NONAME;
	memcpy(canon, name, l);
	canon[l] = 0;

	if (family != AF_INET) {
		unsigned char a6[16];
		if (!(err6 = net_dns(OP_RESOLVE_AAAA, canon, l, a6, 16))) {
			buf[cnt] = (struct address){ .family = AF_INET6 };
			memcpy(buf[cnt++].addr, a6, 16);
		}
	}
	if (family != AF_INET6) {
		unsigned char a4[4];
		if (!(err4 = net_dns(OP_RESOLVE_A, canon, l, a4, 4))) {
			buf[cnt] = (struct address){ .family = AF_INET };
			memcpy(buf[cnt++].addr, a4, 4);
		}
	}
	if (cnt) return cnt;
	/* Off Direct an IPv4 address of the stands of the process for the name;
	 * there is none for IPv6, so an IPv6-only lookup fails as before. */
	if (family != AF_INET6 && err4 == OFF_DIRECT) {
		unsigned char a4[4];
		if (l > 253 || __nonos_stand_in(canon, l, a4)) return EAI_FAIL;
		buf[0] = (struct address){ .family = AF_INET };
		memcpy(buf[0].addr, a4, 4);
		return 1;
	}
	if (err6 == OFF_DIRECT) err6 = EAI_FAIL;
	if (err4 == OFF_DIRECT) err4 = EAI_FAIL;
	/* A type the service does not answer found nothing, and only the other
	 * type answer says why. */
	if (err6 == NO_SUCH_TYPE) err6 = family == AF_INET6 ? EAI_NONAME : err4;
	if (err4 == NO_SUCH_TYPE) err4 = family == AF_INET ? EAI_NONAME : err6;
	/* Nothing found: say the least final reason either type gave. */
	if (family == AF_INET) return err4;
	if (family == AF_INET6) return err6;
	if (err4 == EAI_AGAIN || err6 == EAI_AGAIN) return EAI_AGAIN;
	if (err4 == EAI_FAIL || err6 == EAI_FAIL) return EAI_FAIL;
	return EAI_NONAME;
}

static const struct policy {
	unsigned char addr[16];
	unsigned char len, mask;
	unsigned char prec, label;
} defpolicy[] = {
	{ "\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\1", 15, 0xff, 50, 0 },
	{ "\0\0\0\0\0\0\0\0\0\0\xff\xff", 11, 0xff, 35, 4 },
	{ "\x20\2", 1, 0xff, 30, 2 },
	{ "\x20\1", 3, 0xff, 5, 5 },
	{ "\xfc", 0, 0xfe, 3, 13 },
#if 0
	/* These are deprecated and/or returned to the address
	 * pool, so despite the RFC, treating them as special
	 * is probably wrong. */
	{ "", 11, 0xff, 1, 3 },
	{ "\xfe\xc0", 1, 0xc0, 1, 11 },
	{ "\x3f\xfe", 1, 0xff, 1, 12 },
#endif
	/* Last rule must match all addresses to stop loop. */
	{ "", 0, 0, 40, 1 },
};

static const struct policy *policyof(const struct in6_addr *a)
{
	int i;
	for (i=0; ; i++) {
		if (memcmp(a->s6_addr, defpolicy[i].addr, defpolicy[i].len))
			continue;
		if ((a->s6_addr[defpolicy[i].len] & defpolicy[i].mask)
		    != defpolicy[i].addr[defpolicy[i].len])
			continue;
		return defpolicy+i;
	}
}

static int labelof(const struct in6_addr *a)
{
	return policyof(a)->label;
}

static int scopeof(const struct in6_addr *a)
{
	if (IN6_IS_ADDR_MULTICAST(a)) return a->s6_addr[1] & 15;
	if (IN6_IS_ADDR_LINKLOCAL(a)) return 2;
	if (IN6_IS_ADDR_LOOPBACK(a)) return 2;
	if (IN6_IS_ADDR_SITELOCAL(a)) return 5;
	return 14;
}

static int prefixmatch(const struct in6_addr *s, const struct in6_addr *d)
{
	/* FIXME: The common prefix length should be limited to no greater
	 * than the nominal length of the prefix portion of the source
	 * address. However the definition of the source prefix length is
	 * not clear and thus this limiting is not yet implemented. */
	unsigned i;
	for (i=0; i<128 && !((s->s6_addr[i/8]^d->s6_addr[i/8])&(128>>(i%8))); i++);
	return i;
}

#define DAS_USABLE              0x40000000
#define DAS_MATCHINGSCOPE       0x20000000
#define DAS_MATCHINGLABEL       0x10000000
#define DAS_PREC_SHIFT          20
#define DAS_SCOPE_SHIFT         16
#define DAS_PREFIX_SHIFT        8
#define DAS_ORDER_SHIFT         0

static int addrcmp(const void *_a, const void *_b)
{
	const struct address *a = _a, *b = _b;
	return b->sortkey - a->sortkey;
}

int __lookup_name(struct address buf[static MAXADDRS], char canon[static 256], const char *name, int family, int flags)
{
	int cnt = 0, i, j;

	*canon = 0;
	if (name) {
		/* reject empty name and check len so it fits into temp bufs */
		size_t l = strnlen(name, 255);
		if (l-1 >= 254)
			return EAI_NONAME;
		memcpy(canon, name, l+1);
	}

	/* Procedurally, a request for v6 addresses with the v4-mapped
	 * flag set is like a request for unspecified family, followed
	 * by filtering of the results. */
	if (flags & AI_V4MAPPED) {
		if (family == AF_INET6) family = AF_UNSPEC;
		else flags -= AI_V4MAPPED;
	}

	/* Try each backend until there is at least one result. */
	cnt = name_from_null(buf, name, family, flags);
	if (!cnt) cnt = name_from_numeric(buf, name, family);
	if (!cnt && !(flags & AI_NUMERICHOST)) {
		cnt = name_from_hosts(buf, canon, name, family);
		if (!cnt) cnt = name_from_localhost(buf, canon, name, family);
		if (!cnt) cnt = name_from_dns_search(buf, canon, name, family);
	}
	if (cnt<=0) return cnt ? cnt : EAI_NONAME;

	/* Filter/transform results for v4-mapped lookup, if requested. */
	if (flags & AI_V4MAPPED) {
		if (!(flags & AI_ALL)) {
			/* If any v6 results exist, remove v4 results. */
			for (i=0; i<cnt && buf[i].family != AF_INET6; i++);
			if (i<cnt) {
				for (j=0; i<cnt; i++) {
					if (buf[i].family == AF_INET6)
						buf[j++] = buf[i];
				}
				cnt = i = j;
			}
		}
		/* Translate any remaining v4 results to v6 */
		for (i=0; i<cnt; i++) {
			if (buf[i].family != AF_INET) continue;
			memcpy(buf[i].addr+12, buf[i].addr, 4);
			memcpy(buf[i].addr, "\0\0\0\0\0\0\0\0\0\0\xff\xff", 12);
			buf[i].family = AF_INET6;
		}
	}

	/* No further processing is needed if there are fewer than 2
	 * results or if there are only IPv4 results. */
	if (cnt<2 || family==AF_INET) return cnt;
	for (i=0; i<cnt; i++) if (buf[i].family != AF_INET) break;
	if (i==cnt) return cnt;

	int cs;
	pthread_setcancelstate(PTHREAD_CANCEL_DISABLE, &cs);

	/* The following implements a subset of RFC 3484/6724 destination
	 * address selection by generating a single 31-bit sort key for
	 * each address. Rules 3, 4, and 7 are omitted for having
	 * excessive runtime and code size cost and dubious benefit.
	 * So far the label/precedence table cannot be customized. */
	for (i=0; i<cnt; i++) {
		int family = buf[i].family;
		int key = 0;
		struct sockaddr_in6 sa6 = { 0 }, da6 = {
			.sin6_family = AF_INET6,
			.sin6_scope_id = buf[i].scopeid,
			.sin6_port = 65535
		};
		struct sockaddr_in sa4 = { 0 }, da4 = {
			.sin_family = AF_INET,
			.sin_port = 65535
		};
		void *sa, *da;
		socklen_t salen, dalen;
		if (family == AF_INET6) {
			memcpy(da6.sin6_addr.s6_addr, buf[i].addr, 16);
			da = &da6; dalen = sizeof da6;
			sa = &sa6; salen = sizeof sa6;
		} else {
			memcpy(sa6.sin6_addr.s6_addr,
				"\0\0\0\0\0\0\0\0\0\0\xff\xff", 12);
			memcpy(da6.sin6_addr.s6_addr+12, buf[i].addr, 4);
			memcpy(da6.sin6_addr.s6_addr,
				"\0\0\0\0\0\0\0\0\0\0\xff\xff", 12);
			memcpy(da6.sin6_addr.s6_addr+12, buf[i].addr, 4);
			memcpy(&da4.sin_addr, buf[i].addr, 4);
			da = &da4; dalen = sizeof da4;
			sa = &sa4; salen = sizeof sa4;
		}
		const struct policy *dpolicy = policyof(&da6.sin6_addr);
		int dscope = scopeof(&da6.sin6_addr);
		int dlabel = dpolicy->label;
		int dprec = dpolicy->prec;
		int prefixlen = 0;
		int fd = socket(family, SOCK_DGRAM|SOCK_CLOEXEC, IPPROTO_UDP);
		if (fd >= 0) {
			if (!connect(fd, da, dalen)) {
				key |= DAS_USABLE;
				if (!getsockname(fd, sa, &salen)) {
					if (family == AF_INET) memcpy(
						sa6.sin6_addr.s6_addr+12,
						&sa4.sin_addr, 4);
					if (dscope == scopeof(&sa6.sin6_addr))
						key |= DAS_MATCHINGSCOPE;
					if (dlabel == labelof(&sa6.sin6_addr))
						key |= DAS_MATCHINGLABEL;
					prefixlen = prefixmatch(&sa6.sin6_addr,
						&da6.sin6_addr);
				}
			}
			close(fd);
		}
		key |= dprec << DAS_PREC_SHIFT;
		key |= (15-dscope) << DAS_SCOPE_SHIFT;
		key |= prefixlen << DAS_PREFIX_SHIFT;
		key |= (MAXADDRS-i) << DAS_ORDER_SHIFT;
		buf[i].sortkey = key;
	}
	qsort(buf, cnt, sizeof *buf, addrcmp);

	pthread_setcancelstate(cs, 0);

	return cnt;
}
