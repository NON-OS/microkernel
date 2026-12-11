/* The tests of route_tests.c, for the table of sys_tests.c. */
#ifndef ROUTE_TESTS_H
#define ROUTE_TESTS_H

int zig_calls_routed(void), eventfd_routed(void);

#define ROUTE_TESTS \
	{ "zig_calls_routed", zig_calls_routed }, \
	{ "eventfd_routed", eventfd_routed },

#endif
