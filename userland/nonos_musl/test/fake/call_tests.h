/* The tests of the calls answered in files of their own (epoll_tests.c,
 * epoll_refusal_tests.c, hint_tests.c, eventfd_tests.c, opath_tests.c,
 * vectored_tests.c, main_stack_tests.c, tool_form_tests.c,
 * spawn_form_tests.c, dir_mode_tests.c, sysinfo_abi_tests.c, memfd_tests.c,
 * list_tests.c, realpath_tests.c, realpath_link_tests.c, console_tests.c,
 * race_tests.c, spawn_root_tests.c, start_blob_tests.c, link_tests.h), for the
 * table of tests.c. */
#ifndef CALL_TESTS_H
#define CALL_TESTS_H

#include "link_tests.h"

int epoll_timer(void), epoll_level_turns(void), epoll_closed_dropped(void), epoll_refusals(void);
int fadvise_cases(void), fallocate_cases(void), memlock_cases(void), mempolicy_cases(void), sysinfo_cases(void);
int sysinfo_kernel_layout(void), memfd_cases(void);
int eventfd_counts(void), eventfd_semaphore(void), eventfd_wakes(void);
int opath_tmpdir(void), opath_flags(void), chmod_dir_mode(void), wide_listing(void), wide_listing_no_pages(void);
int wide_listing_stuck(void), long_dir_listing(void);
int vectored_at(void), vectored_v2(void), vectored_refusals(void);
int main_stack_bounds(void), thread_stack_kept(void);
int tool_form_rooted(void), tool_form_refusals(void), tool_form_unrooted(void), tool_form_root_error(void);
int tool_form_odd_answers(void), tool_form_cert_alone(void), tool_form_cert_unread(void);
int tool_form_elf_unread(void), spawn_form_signed_resend(void), spawn_form_tool_no_routes(void);
int start_blob_large(void), start_blob_past(void), start_blob_vars(void), start_blob_words(void);
int spawn_root_named(void), spawn_root_environ(void), spawn_root_unresolved(void);
int realpath_rooted(void), realpath_unrooted(void), realpath_link(void), realpath_link_shut(void);
int console_full_waits(void), console_nonblock(void), console_broken(void), console_empty_waits(void);
int flags_race(void), tty_race(void);

#define CALL_TESTS \
	{ "epoll_timer", epoll_timer }, { "epoll_level_turns", epoll_level_turns }, \
	{ "epoll_closed_dropped", epoll_closed_dropped }, { "epoll_refusals", epoll_refusals }, \
	{ "fadvise_cases", fadvise_cases }, { "fallocate_cases", fallocate_cases }, \
	{ "memlock_cases", memlock_cases }, { "mempolicy_cases", mempolicy_cases }, \
	{ "memfd_cases", memfd_cases }, \
	{ "sysinfo_cases", sysinfo_cases }, { "sysinfo_kernel_layout", sysinfo_kernel_layout }, \
	{ "eventfd_counts", eventfd_counts }, { "eventfd_semaphore", eventfd_semaphore }, \
	{ "eventfd_wakes", eventfd_wakes }, { "opath_tmpdir", opath_tmpdir }, { "opath_flags", opath_flags }, \
	{ "chmod_dir_mode", chmod_dir_mode }, { "wide_listing", wide_listing }, \
	{ "wide_listing_no_pages", wide_listing_no_pages }, { "wide_listing_stuck", wide_listing_stuck }, \
	{ "long_dir_listing", long_dir_listing }, \
	{ "vectored_at", vectored_at }, { "vectored_v2", vectored_v2 }, { "vectored_refusals", vectored_refusals }, \
	{ "main_stack_bounds", main_stack_bounds }, { "thread_stack_kept", thread_stack_kept }, \
	{ "tool_form_rooted", tool_form_rooted }, { "tool_form_refusals", tool_form_refusals }, \
	{ "tool_form_unrooted", tool_form_unrooted }, { "tool_form_root_error", tool_form_root_error }, \
	{ "tool_form_odd_answers", tool_form_odd_answers }, { "tool_form_cert_alone", tool_form_cert_alone }, \
	{ "tool_form_cert_unread", tool_form_cert_unread }, { "spawn_form_signed_resend", spawn_form_signed_resend }, \
	{ "tool_form_elf_unread", tool_form_elf_unread }, { "spawn_form_tool_no_routes", spawn_form_tool_no_routes }, \
	{ "start_blob_large", start_blob_large }, { "start_blob_past", start_blob_past }, \
	{ "start_blob_vars", start_blob_vars }, { "start_blob_words", start_blob_words }, \
	{ "spawn_root_named", spawn_root_named }, { "spawn_root_environ", spawn_root_environ }, \
	{ "spawn_root_unresolved", spawn_root_unresolved }, \
	{ "realpath_rooted", realpath_rooted }, { "realpath_unrooted", realpath_unrooted }, \
	{ "realpath_link", realpath_link }, { "realpath_link_shut", realpath_link_shut }, \
	{ "console_full_waits", console_full_waits }, { "console_empty_waits", console_empty_waits }, \
	{ "console_nonblock", console_nonblock }, { "console_broken", console_broken }, \
	LINK_TESTS

#endif
