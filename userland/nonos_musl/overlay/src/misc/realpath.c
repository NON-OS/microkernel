/*
 * NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * The realpath of musl 1.2.6, its comments and blank lines left out, but for
 * a rooted process: no readlink at or above its root, and below it an EACCES
 * of readlink decided by a stat that does not follow (src/nonos/root_prefix.c).
 */
#include <stdlib.h>
#include <limits.h>
#include <errno.h>
#include <unistd.h>
#include <string.h>
#include <fcntl.h>
#include <sys/stat.h>

hidden size_t __nonos_file_root(char *root, size_t cap);
hidden int __nonos_root_holds(const char *p, size_t q, const char *root, size_t rl);

static size_t slash_len(const char *s)
{
	const char *s0 = s;
	while (*s == '/') s++;
	return s-s0;
}
/* Whether a prefix below the root whose readlink was refused EACCES is no
 * link: the root gate may refuse a rooted caller every READLINK, and the
 * store shows a link only to its maker, so a stat that does not follow
 * decides. A link, or a refused stat, is the error of the walk. */
static int not_a_link(const char *path)
{
	struct stat st;
	if (fstatat(AT_FDCWD, path, &st, AT_SYMLINK_NOFOLLOW)) return 0;
	if (S_ISLNK(st.st_mode)) return errno = EACCES, 0;
	return 1;
}
char *realpath(const char *restrict filename, char *restrict resolved)
{
	char stack[PATH_MAX+1];
	char output[PATH_MAX];
	char root[PATH_MAX];
	size_t p, q, l, l0, cnt=0, nup=0, rl;
	int check_dir=0;
	if (!filename) { errno = EINVAL; return 0; }
	l = strnlen(filename, sizeof stack);
	if (!l) { errno = ENOENT; return 0; }
	if (l >= PATH_MAX) goto toolong;
	p = sizeof stack - l - 1;
	q = 0;
	memcpy(stack+p, filename, l+1);
	rl = __nonos_file_root(root, sizeof root);
restart:
	for (; ; p+=slash_len(stack+p)) {
		if (stack[p] == '/') {
			check_dir=0;
			nup=0;
			q=0;
			output[q++] = '/';
			p++;
			if (stack[p] == '/' && stack[p+1] != '/')
				output[q++] = '/';
			continue;
		}
		char *z = __strchrnul(stack+p, '/');
		l0 = l = z-(stack+p);
		if (!l && !check_dir) break;
		if (l==1 && stack[p]=='.') {
			p += l;
			continue;
		}
		if (q && output[q-1] != '/') {
			if (!p) goto toolong;
			stack[--p] = '/';
			l++;
		}
		if (q+l >= PATH_MAX) goto toolong;
		memcpy(output+q, stack+p, l);
		output[q+l] = 0;
		p += l;
		int up = 0;
		if (l0==2 && stack[p-2]=='.' && stack[p-1]=='.') {
			up = 1;
			if (q <= 3*nup) {
				nup++;
				q += l;
				continue;
			}
			if (!check_dir) goto skip_readlink;
		}
		if (__nonos_root_holds(output, q+l, root, rl)) goto skip_readlink;
		ssize_t k = readlink(output, stack, p);
		if (k==p) goto toolong;
		if (!k) { errno = ENOENT; return 0; }
		if (k<0) {
			if (errno != EINVAL && !(rl && errno == EACCES && not_a_link(output))) return 0;
skip_readlink:
			check_dir = 0;
			if (up) {
				while(q && output[q-1]!='/') q--;
				if (q>1 && (q>2 || output[0]!='/')) q--;
				continue;
			}
			if (l0) q += l;
			check_dir = stack[p];
			continue;
		}
		if (++cnt == SYMLOOP_MAX) { errno = ELOOP; return 0; }
		if (stack[k-1]=='/') while (stack[p]=='/') p++;
		p -= k;
		memmove(stack+p, stack, k);
		goto restart;
	}
 	output[q] = 0;
	if (output[0] != '/') {
		if (!getcwd(stack, sizeof stack)) return 0;
		l = strlen(stack);
		p = 0;
		while (nup--) {
			while(l>1 && stack[l-1]!='/') l--;
			if (l>1) l--;
			p += 2;
			if (p<q) p++;
		}
		if (q-p && stack[l-1]!='/') stack[l++] = '/';
		if (l + (q-p) + 1 >= PATH_MAX) goto toolong;
		memmove(output + l, output + p, q - p + 1);
		memcpy(output, stack, l);
		q = l + q-p;
	}
	if (resolved) return memcpy(resolved, output, q+1);
	else return strdup(output);
toolong:
	errno = ENAMETOOLONG;
	return 0;
}
