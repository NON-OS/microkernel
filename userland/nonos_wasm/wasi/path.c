/*
 * A guest path resolved below the directory descriptor it names, as the
 * host path to act on. The walk is a component at a time: `.` stays, `..`
 * steps back only as far as the directory itself, and a symbolic link is
 * read and its target walked in its place by the same rules, so neither a
 * `..` nor a link reaches past the directory the module was handed. An
 * absolute path or target is ENOTCAPABLE: WASI paths are relative to their
 * descriptor. The last component is followed only when asked (lookupflags).
 */
#define _GNU_SOURCE
#include <errno.h>
#include <string.h>
#include <sys/stat.h>
#include <unistd.h>

#include "nonos_wasi.h"

#define MAX_HOPS 40

/* Take the first component of `todo` into `comp`, leaving the rest. */
static int next(char *todo, char *comp)
{
	char *slash = strchr(todo, '/');
	size_t n = slash ? (size_t)(slash - todo) : strlen(todo);
	memcpy(comp, todo, n);
	comp[n] = '\0';
	memmove(todo, todo + n + (slash ? 1 : 0), strlen(todo + n + (slash ? 1 : 0)) + 1);
	return slash != NULL;
}

static __wasi_errno_t join(char *out, const char *base, const char *rel, const char *comp)
{
	int n = snprintf(out, PATH_MAX, "%s%s%s%s%s", base, *rel ? "/" : "", rel,
		*comp ? "/" : "", comp);
	return n < 0 || n >= PATH_MAX ? __WASI_ERRNO_NAMETOOLONG : __WASI_ERRNO_SUCCESS;
}

__wasi_errno_t wasi_resolve(const wasi_fd *dir, const char *path, uint32_t len,
	int follow_last, char out[PATH_MAX])
{
	char todo[PATH_MAX], rel[PATH_MAX] = "", comp[PATH_MAX], link[PATH_MAX];
	int hops = 0;
	if (dir->kind != SLOT_DIR)
		return __WASI_ERRNO_NOTDIR;
	if (len == 0)
		return __WASI_ERRNO_NOENT;
	if (len >= PATH_MAX)
		return __WASI_ERRNO_NAMETOOLONG;
	if (memchr(path, '\0', len))
		return __WASI_ERRNO_ILSEQ;
	if (path[0] == '/')
		return __WASI_ERRNO_NOTCAPABLE;
	memcpy(todo, path, len);
	todo[len] = '\0';
	while (*todo) {
		int more = next(todo, comp);
		if (!*comp || !strcmp(comp, "."))
			continue;
		if (!strcmp(comp, "..")) {
			char *cut = strrchr(rel, '/');
			if (!*rel)
				return __WASI_ERRNO_NOTCAPABLE;
			if (cut)
				*cut = '\0';
			else
				*rel = '\0';
			continue;
		}
		__wasi_errno_t e = join(out, dir->path, rel, comp);
		if (e)
			return e;
		struct stat st;
		int last = !more && !*todo;
		if ((!last || follow_last) && !lstat(out, &st) && S_ISLNK(st.st_mode)) {
			ssize_t n = readlink(out, link, sizeof link - 1);
			if (n < 0)
				return wasi_errno(errno);
			link[n] = '\0';
			if (++hops > MAX_HOPS)
				return __WASI_ERRNO_LOOP;
			if (link[0] == '/')
				return __WASI_ERRNO_NOTCAPABLE;
			size_t tl = strlen(todo);
			if ((size_t)n + 1 + tl >= sizeof todo)
				return __WASI_ERRNO_NAMETOOLONG;
			memmove(todo + n + (tl ? 1 : 0), todo, tl + 1);
			memcpy(todo, link, (size_t)n);
			if (tl)
				todo[n] = '/';
			continue;
		}
		size_t rl = strlen(rel);
		if (rl + 1 + strlen(comp) >= sizeof rel)
			return __WASI_ERRNO_NAMETOOLONG;
		if (rl)
			rel[rl++] = '/';
		strcpy(rel + rl, comp);
	}
	return join(out, dir->path, rel, "");
}
