/* The tests of route_tests.c, for the table of sys_tests.c, with the
 * memory calls sys.c routes to map.c (map_tests.h) and the CPU clocks it
 * routes to cputime.c (cputime_tests.c, cpu_clock_id_tests.c), chown,
 * which fd.c routes to chown.c (chown_tests.c), and the lookup of a ".."
 * (dotdot_tests.c), the thread name of prctl (thread_name_tests.c), the
 * signals one thread sends another (thread_sig_tests.h), shm_open
 * (shm_tests.c), an exit seen by a thread the exiting one did not start
 * (exit_group_tests.c), the real interval timer (itimer_tests.c), the
 * priority of the process (prio_tests.c), its parent (ppid_tests.c)
 * the pipe and poll waits a signal ends (thread_pipe_tests.c) and the
 * files and zones __map_file reads (map_whole_tests.c, zone_pack_tests.c,
 * zone_pack_lies_tests.c, tzif_tests.c, tzif_rule_tests.c). */
#ifndef ROUTE_TESTS_H
#define ROUTE_TESTS_H

#include "map_tests.h"
#include "thread_sig_tests.h"

int zig_calls_routed(void), eventfd_routed(void);
int cpu_time_advances(void), cpu_time_units(void), cpu_time_refusals(void), cpu_clock_ids(void),
	cpu_clock_id_made(void), chown_unchanged(void), chown_refusals(void), dotdot_looked_up(void), cwd_removed(void),
	thread_name_kept(void), shm_named(void), shm_names_refused(void),
	sem_named_open(void), sem_named_kept(void), sem_named_other(void), sem_named_refused(void),
	exit_ends_others(void), itimer_runs(void), itimer_other_thread(void), itimer_ends_waits(void), itimer_refusals(void),
	priority_fixed(void), chroot_refused(void),
	ppid_named(void), ppid_after_start(void), ppid_zero_parent(void), ppid_refusals(void),
	pipe_signal_ends_read(void), pipe_signal_ends_write(void),
	poll_signal_ends_wait(void), pipe_signal_ends_child_read(void), sig_wait_counts_wakes(void), sig_wait_deadline(void),
	map_whole_copies(void), map_whole_refusals(void), map_whole_short(void), map_whole_errors(void),
	zone_pack_found(void), zone_pack_missing(void), zone_pack_lies(void), zone_pack_short(void), zone_pack_closed(void),
	tzif_sound_passes(void), tzif_bounds(void), tzif_rules(void), tzif_through_map_file(void);

#define ROUTE_TESTS \
	{ "zig_calls_routed", zig_calls_routed }, \
	{ "eventfd_routed", eventfd_routed }, \
	{ "cpu_time_advances", cpu_time_advances }, \
	{ "cpu_time_units", cpu_time_units }, \
	{ "cpu_time_refusals", cpu_time_refusals }, \
	{ "cpu_clock_ids", cpu_clock_ids }, \
	{ "cpu_clock_id_made", cpu_clock_id_made }, \
	{ "chown_unchanged", chown_unchanged }, \
	{ "chown_refusals", chown_refusals }, \
	{ "dotdot_looked_up", dotdot_looked_up }, \
	{ "cwd_removed", cwd_removed }, \
	{ "thread_name_kept", thread_name_kept }, \
	{ "shm_named", shm_named }, \
	{ "shm_names_refused", shm_names_refused }, \
	{ "sem_named_open", sem_named_open }, \
	{ "sem_named_kept", sem_named_kept }, \
	{ "sem_named_other", sem_named_other }, \
	{ "sem_named_refused", sem_named_refused }, \
	THREAD_SIG_TESTS \
	{ "exit_ends_others", exit_ends_others }, \
	{ "itimer_runs", itimer_runs }, { "itimer_other_thread", itimer_other_thread }, \
	{ "itimer_ends_waits", itimer_ends_waits }, { "itimer_refusals", itimer_refusals }, \
	{ "priority_fixed", priority_fixed }, { "chroot_refused", chroot_refused }, \
	{ "ppid_named", ppid_named }, { "ppid_after_start", ppid_after_start }, \
	{ "ppid_zero_parent", ppid_zero_parent }, { "ppid_refusals", ppid_refusals }, \
	{ "pipe_signal_ends_read", pipe_signal_ends_read }, { "pipe_signal_ends_write", pipe_signal_ends_write }, \
	{ "poll_signal_ends_wait", poll_signal_ends_wait }, { "pipe_signal_ends_child_read", pipe_signal_ends_child_read }, \
	{ "sig_wait_counts_wakes", sig_wait_counts_wakes }, { "sig_wait_deadline", sig_wait_deadline }, \
	{ "map_whole_copies", map_whole_copies }, { "map_whole_refusals", map_whole_refusals }, \
	{ "map_whole_short", map_whole_short }, { "zone_pack_found", zone_pack_found }, \
	{ "zone_pack_missing", zone_pack_missing }, { "zone_pack_lies", zone_pack_lies }, \
	{ "map_whole_errors", map_whole_errors }, { "zone_pack_short", zone_pack_short }, \
	{ "zone_pack_closed", zone_pack_closed }, { "tzif_sound_passes", tzif_sound_passes }, \
	{ "tzif_bounds", tzif_bounds }, { "tzif_rules", tzif_rules }, { "tzif_through_map_file", tzif_through_map_file }, \
	MAP_TESTS

#endif
