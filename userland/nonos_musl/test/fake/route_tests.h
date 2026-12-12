/* The tests of route_tests.c, for the table of sys_tests.c, with the
 * memory calls sys.c routes to map.c (map_tests.h). */
#ifndef ROUTE_TESTS_H
#define ROUTE_TESTS_H

#include "map_tests.h"

int zig_calls_routed(void), eventfd_routed(void);

#define ROUTE_TESTS \
	{ "zig_calls_routed", zig_calls_routed }, \
	{ "eventfd_routed", eventfd_routed }, \
	MAP_TESTS

#endif
