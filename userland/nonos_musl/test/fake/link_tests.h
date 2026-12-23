/*
 * NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * The link tests (link_tests.c, link_refusal_tests.c), for the table of
 * tests.c by call_tests.h.
 */
#ifndef LINK_TESTS_H
#define LINK_TESTS_H

int link_tree(const char *link);
int link_symlink(void), link_readlink(void), link_readlink_cut(void), link_readlink_einval(void);
int link_readlinkat(void), link_refusals(void), link_hard(void), link_rooted(void), link_foreign(void);
int link_realpath(void);

#define LINK_TESTS \
	{ "link_symlink", link_symlink }, \
	{ "link_readlink", link_readlink }, { "link_readlink_cut", link_readlink_cut }, \
	{ "link_readlink_einval", link_readlink_einval }, { "link_readlinkat", link_readlinkat }, \
	{ "link_refusals", link_refusals }, { "link_hard", link_hard }, { "link_rooted", link_rooted }, \
	{ "link_foreign", link_foreign }, \
	{ "link_realpath", link_realpath },

#endif
