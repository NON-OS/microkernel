/*
 * NONOS: the raw DNS message interface (res_query, res_search, res_send and
 * the reverse lookups of getnameinfo that use it) has nothing to send to:
 * names are resolved by net.dns, which answers names, not DNS messages, and
 * a program may not query nameservers of its own (src/network/lookup_name.c).
 * Every query fails, as one would with no nameserver reachable: res_query
 * and kin return -1, and getnameinfo gives the numeric form, or EAI_NONAME
 * when NI_NAMEREQD asks for a name.
 */
#include <errno.h>
#include <resolv.h>
#include "lookup.h"

int __res_msend_rc(int nqueries, const unsigned char *const *queries,
	const int *qlens, unsigned char *const *answers, int *alens, int asize,
	const struct resolvconf *conf)
{
	(void)nqueries; (void)queries; (void)qlens; (void)answers;
	(void)alens; (void)asize; (void)conf;
	errno = ENOSYS;
	return -1;
}

int __res_msend(int nqueries, const unsigned char *const *queries,
	const int *qlens, unsigned char *const *answers, int *alens, int asize)
{
	return __res_msend_rc(nqueries, queries, qlens, answers, alens, asize, 0);
}
