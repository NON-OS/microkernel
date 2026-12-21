/* futex2 test helpers shared by futex2_tests.c, futex2_requeue_tests.c and
 * futex_wake_op_tests.c. */
#ifndef FUTEX2_TESTS_H
#define FUTEX2_TESTS_H

#include <pthread.h>

#define U32 2       /* FUTEX2_SIZE_U32 */
#define PRIV 128    /* FUTEX2_PRIVATE */

/* The word the waiter sleeps on, and what its futex_wait answered. */
extern int futex2_word;
extern long futex2_woke;

/* Start a thread waiting on futex2_word (value 0) and return once it
 * sleeps in the fake kernel. */
void futex2_start_waiter(pthread_t *t);

int futex2_wait_checks(void), futex2_wait_woken(void);         /* futex2_tests.c */
int futex2_requeue_checks(void), futex2_requeue_wakes(void), futex2_requeue_capped(void);
int futex_wake_op_values(void), futex_wake_op_wakes(void);    /* futex_wake_op_tests.c */

#define FUTEX2_TESTS \
	{ "futex2_wait_checks", futex2_wait_checks }, \
	{ "futex2_wait_woken", futex2_wait_woken }, \
	{ "futex2_requeue_checks", futex2_requeue_checks }, \
	{ "futex2_requeue_wakes", futex2_requeue_wakes }, \
	{ "futex2_requeue_capped", futex2_requeue_capped }, \
	{ "futex_wake_op_values", futex_wake_op_values }, \
	{ "futex_wake_op_wakes", futex_wake_op_wakes },

#endif
