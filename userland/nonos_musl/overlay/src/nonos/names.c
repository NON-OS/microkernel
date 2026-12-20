/*
 * The addresses this process hands out for names off Direct
 * (abi/services.toml [sockets.route]). While the network of the person is Tor or
 * Nym, net.dns resolves nothing in the clear and answers NOT_DIRECT; the
 * resolver then gives the name an address of the process in
 * 240.0.0.0/8, which RFC 1112 reserves and no network routes, and a connect
 * to that address is sent to net.sockets by the name it stands for
 * (CONNECT_HOST), whose tunnel lets the exit resolve it. The same table as
 * nonos-std (sys/net/connection/nonos/name_map.rs): it only grows, a name
 * keeps its address for the life of the process, and an address never
 * stands for a second name. Names compare without regard to ASCII case.
 */
#include <stdint.h>
#include <stdlib.h>
#include <string.h>
#include <strings.h>
#include "lock.h"
#include "nonos.h"
#include "threads.h"

#define FIRST_OCTET 240
#define NAMES_MAX ((1u << 24) - 1)

static volatile int lock[1];
static char **names;          /* by index; address 240.0.0.1 is index 0 */
static uint32_t count, cap;
static uint32_t *slots;       /* open addressing: index + 1, 0 for empty */
static uint32_t nslots;       /* a power of two, at least twice count */

static uint32_t hash(const char *s, size_t l)
{
	uint32_t h = 2166136261u;
	for (size_t i = 0; i < l; i++) {
		unsigned char c = s[i];
		if (c >= 'A' && c <= 'Z') c += 'a' - 'A';
		h = (h ^ c) * 16777619u;
	}
	return h;
}

/* The slot holding `s`, or the empty one where it would go. */
static uint32_t *slot_of(const char *s, size_t l)
{
	for (uint32_t i = hash(s, l) & (nslots - 1);; i = (i + 1) & (nslots - 1)) {
		uint32_t at = slots[i];
		if (!at) return &slots[i];
		const char *n = names[at - 1];
		if (strlen(n) == l && !strncasecmp(n, s, l)) return &slots[i];
	}
}

static int grow(void)
{
	if (count == cap) {
		uint32_t ncap = cap ? cap * 2 : 16;
		char **nn = realloc(names, ncap * sizeof *nn);
		if (!nn) return -1;
		names = nn, cap = ncap;
	}
	if (2 * (count + 1) <= nslots) return 0;
	uint32_t n = nslots ? nslots * 2 : 32;
	uint32_t *ns = calloc(n, sizeof *ns), *old = slots;
	if (!ns) return -1;
	slots = ns, nslots = n;
	for (uint32_t i = 0; i < count; i++) *slot_of(names[i], strlen(names[i])) = i + 1;
	free(old);
	return 0;
}

static void address_of(uint32_t index, unsigned char ip[4])
{
	uint32_t n = index + 1;
	ip[0] = FIRST_OCTET, ip[1] = n >> 16, ip[2] = n >> 8, ip[3] = n;
}

/* The address for the `l` bytes of `name`, the one it had before if any: 0,
 * or -1 when the range is spent or memory ran out. */
hidden int __nonos_stand_in(const char *name, size_t l, unsigned char ip[4])
{
	int r = -1;
	__nonos_enter();    /* called from getaddrinfo, not through __nonos_syscall */
	LOCK(lock);
	if (count < NAMES_MAX && !grow()) {
		uint32_t *s = slot_of(name, l);
		if (!*s) {
			char *copy = malloc(l + 1);
			if (!copy) goto out;
			memcpy(copy, name, l);
			copy[l] = 0;
			names[count++] = copy;
			*s = count;
		}
		address_of(*s - 1, ip);
		r = 0;
	}
out:
	UNLOCK(lock);
	__nonos_leave();
	return r;
}

/* The name `ip` stands for, copied into `out` (room for 254 bytes), and its
 * length; 0 when this process gave `ip` no name. */
hidden size_t __nonos_name_of(const unsigned char ip[4], char out[254])
{
	size_t l = 0;
	if (ip[0] != FIRST_OCTET) return 0;
	uint32_t n = (uint32_t)ip[1] << 16 | (uint32_t)ip[2] << 8 | ip[3];
	LOCK(lock);
	if (n && n <= count) {
		l = strlen(names[n - 1]);
		memcpy(out, names[n - 1], l);
	}
	UNLOCK(lock);
	return l;
}
