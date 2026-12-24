/*
 * NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * The link tests (link_tests.c, link_refusal_tests.c, link_stat_tests.c,
 * list_link_tests.c, list_link_page_tests.c, link_unlink_tests.c,
 * link_move_tests.c, hard_link_tests.c, hard_link_fd_tests.c), for the table
 * of tests.c by call_tests.h.
 * link_lstat_none goes first: it holds that a process which has made no
 * link asks no NOFOLLOW stat, and each test runs in a process of its own
 * under run.sh.
 */
#ifndef LINK_TESTS_H
#define LINK_TESTS_H

int link_tree(const char *link);
int link_symlink(void), link_readlink(void), link_readlink_cut(void), link_readlink_einval(void);
int link_readlinkat(void), link_refusals(void), link_hard(void), link_rooted(void), link_foreign(void);
int link_lstat_none(void), link_lstat(void), link_lost_reply(void), link_realpath(void);
int list_link_type(void), list_link_nul(void), list_link_merge(void), list_link_old(void);
int list_link_pages(void), list_link_full(void), link_unlink_dir(void), link_unlink_open(void);
int link_rename_dangling(void), link_rename_onto(void), link_open_nofollow(void), link_open_unnoted(void);
int link_utimens(void), hard_names(void), hard_mounts(void), hard_empty_path(void), hard_rooted(void);
int hard_implicit(void), hard_numbers(void);
/* The trees of the hard link tests, and that no second name was left. */
int hard_tree(void), hard_untouched(void);

/* The children of dir as "name=k " with k one of l d f, and the d_off of
 * off_of; 0, or the errno of the open or a read. */
long list_kinds(const char *dir, char *out, unsigned long cap, const char *off_of, long *off);
/* Page i of LIST answered with these bytes (fake_list_marks.c). */
void list_serve(int i, const char *bytes, unsigned long len);

#define LINK_TESTS \
	{ "link_lstat_none", link_lstat_none }, { "link_symlink", link_symlink }, \
	{ "link_readlink", link_readlink }, { "link_readlink_cut", link_readlink_cut }, \
	{ "link_readlink_einval", link_readlink_einval }, { "link_readlinkat", link_readlinkat }, \
	{ "link_refusals", link_refusals }, { "link_hard", link_hard }, { "link_rooted", link_rooted }, \
	{ "link_foreign", link_foreign }, { "link_lstat", link_lstat }, { "link_lost_reply", link_lost_reply }, \
	{ "link_realpath", link_realpath }, { "list_link_type", list_link_type }, \
	{ "list_link_nul", list_link_nul }, { "list_link_merge", list_link_merge }, \
	{ "list_link_old", list_link_old }, { "list_link_pages", list_link_pages }, \
	{ "list_link_full", list_link_full }, { "link_unlink_dir", link_unlink_dir }, \
	{ "link_unlink_open", link_unlink_open }, { "link_rename_dangling", link_rename_dangling }, \
	{ "link_rename_onto", link_rename_onto }, { "link_open_nofollow", link_open_nofollow }, \
	{ "link_open_unnoted", link_open_unnoted }, { "link_utimens", link_utimens }, \
	{ "hard_names", hard_names }, { "hard_mounts", hard_mounts }, \
	{ "hard_empty_path", hard_empty_path }, { "hard_rooted", hard_rooted }, \
	{ "hard_implicit", hard_implicit }, { "hard_numbers", hard_numbers },

#endif
