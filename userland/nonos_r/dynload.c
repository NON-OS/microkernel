/* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * The dynamic loading of R on NONOS, in place of src/unix/dynload.c of
 * the release (build.sh copies it there). The C library of NONOS is
 * static: dlopen fails and makes no call. The base packages and modules
 * with native code are linked into the program instead (static-pkgs.sh),
 * and this table names them: loadLibrary answers the path R gives for a
 * known package (R_HOME/library/NAME/libs/NAME.so) or module
 * (R_HOME/modules/R_ARCH/NAME.so, as R_moduleCdynload writes it) with its
 * entry, and any other path with what dlopen of the C library answers;
 * dlsym answers R_init_NAME alone, so
 * every other routine is found through what R_init_NAME registered. An
 * entry whose R_init_NAME is not linked (a weak reference left at zero,
 * as in bin/exec/R of the make) is not known. The module internet is
 * not linked (static-pkgs.sh): its path is answered as dlopen answers it.
 */
#ifdef HAVE_CONFIG_H
#include <config.h>
#endif
#include <Defn.h>
#include <Rdynpriv.h>
#include <dlfcn.h>
#include <unistd.h>

typedef void (*init_call)(DllInfo *);
#define WEAK_INIT(n) extern void R_init_##n(DllInfo *) __attribute__((weak));
WEAK_INIT(stats) WEAK_INIT(utils) WEAK_INIT(methods) WEAK_INIT(graphics) WEAK_INIT(grDevices)
WEAK_INIT(grid) WEAK_INIT(splines) WEAK_INIT(tools) WEAK_INIT(lapack)

struct linked {
	const char *name, *init_name;
	init_call init;
	int module;
};
#define PKG(n, m) { #n, "R_init_" #n, R_init_##n, m }
static const struct linked table[] = {
	PKG(stats, 0), PKG(utils, 0), PKG(methods, 0), PKG(graphics, 0), PKG(grDevices, 0),
	PKG(grid, 0), PKG(splines, 0), PKG(tools, 0), PKG(lapack, 1),
};
static char refused[256];
/* The directory R_moduleCdynload of src/main/Rdynload.c names. */
#ifdef R_ARCH
#define MODULES "/modules/" R_ARCH "/"
#else
#define MODULES "/modules/"
#endif

/* The entry whose path R gives is `path`, linked; NULL for any other. */
static const struct linked *find(const char *path)
{
	char want[R_PATH_MAX];
	for (size_t i = 0; i < sizeof table / sizeof table[0]; i++) {
		const struct linked *e = &table[i];
		if (e->module) snprintf(want, sizeof want, "%s" MODULES "%s%s", R_Home, e->name, SHLIB_EXT);
		else snprintf(want, sizeof want, "%s/library/%s/libs/%s%s", R_Home, e->name, e->name, SHLIB_EXT);
		if (!strcmp(path, want)) return e->init ? e : NULL;
	}
	return NULL;
}

static void *loadLibrary(const char *path, int asLocal, int now, const char *search)
{
	const struct linked *e = find(path);
	if (e) return (void *)e;
	void *handle = dlopen(path, (asLocal ? RTLD_LOCAL : RTLD_GLOBAL) | (now ? RTLD_NOW : RTLD_LAZY));
	const char *why = dlerror();
	if (handle) {
		dlclose(handle);
		why = "not one of the packages linked into this program";
	}
	snprintf(refused, sizeof refused, "%s", why ? why : "no dynamic loading");
	return NULL;
}

static void closeLibrary(HINSTANCE handle)
{
}

static DL_FUNC R_local_dlsym(DllInfo *info, char const *name)
{
	const struct linked *e = info->handle;
	return strcmp(name, e->init_name) ? NULL : (DL_FUNC)e->init;
}

static void getSystemError(char *buf, int len)
{
	snprintf(buf, (size_t)len, "%s", refused);
}

/* The absolute path of a library, as the dynload.c of the release gives
 * it: ~ expanded, a relative path under the working directory. */
static size_t getFullDLLPath(SEXP call, char *buf, size_t bufsize, const char *path)
{
	char here[R_PATH_MAX];
	const char *full = path;
	if (path[0] == '~') {
		full = R_ExpandFileName(path);
	} else if (path[0] != '/') {
		if (!getcwd(here, sizeof here)) errorcall(call, _("cannot get working directory!"));
		size_t needed = strlen(here) + 1 + strlen(path);
		if (bufsize >= needed + 1) snprintf(buf, bufsize, "%s/%s", here, path);
		return needed;
	}
	size_t needed = strlen(full);
	if (bufsize >= needed + 1) memcpy(buf, full, needed + 1);
	return needed;
}

attribute_hidden void InitFunctionHashing(void)
{
	R_osDynSymbol->loadLibrary = loadLibrary;
	R_osDynSymbol->dlsym = R_local_dlsym;
	R_osDynSymbol->closeLibrary = closeLibrary;
	R_osDynSymbol->getError = getSystemError;
	R_osDynSymbol->deleteCachedSymbols = Rf_deleteCachedSymbols;
	R_osDynSymbol->lookupCachedSymbol = Rf_lookupCachedSymbol;
	R_osDynSymbol->getFullDLLPath = getFullDLLPath;
}
