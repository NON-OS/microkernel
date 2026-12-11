/*
 * WASI preview 1 for wasm3 on the NONOS C library: what the layer files
 * share. A module sees only the descriptors this table gives it: the three
 * standard streams, the directories `--dir` preopened, and what it opened
 * below those. Every path a module names is resolved below the directory
 * descriptor it names and never leaves it (path.c), and every call is held
 * to the rights the descriptor was given (table.c), so a module reaches
 * nothing the person running it did not hand it.
 */
#ifndef NONOS_WASI_H
#define NONOS_WASI_H

#include <stdint.h>
#include <limits.h>

#include "wasm3.h"
#include "m3_env.h"
#include "m3_exception.h"
#include "extra/wasi_core.h"

#define WASI_MAX_FDS 1024
#define WASI_MAX_PREOPENS 64
#define WASI_MAX_ENV 256

/* Preview the last right of 1, which the header wasm3 carries predates. */
#ifndef __WASI_RIGHTS_SOCK_ACCEPT
#define __WASI_RIGHTS_SOCK_ACCEPT ((__wasi_rights_t)1 << 29)
#endif

/* Every right a preopened directory has, and what files below it may inherit. */
#define WASI_RIGHTS_ALL ((__wasi_rights_t)0x3fffffff)

typedef enum { SLOT_FREE, SLOT_STREAM, SLOT_FILE, SLOT_DIR } wasi_kind;

typedef struct {
	wasi_kind kind;
	int host;                 /* the host descriptor */
	char *path;               /* a directory or the host path of the file, absolute */
	char *guest;              /* the guest name of a preopened directory, else NULL */
	__wasi_rights_t base;
	__wasi_rights_t inheriting;
	__wasi_fdflags_t flags;
	uint8_t filetype;
} wasi_fd;

typedef struct {
	int32_t exit_code;
	uint32_t argc;
	const char **argv;
	uint32_t envc;
	const char *env[WASI_MAX_ENV];
} wasi_ctx;

/* The descriptor table (table.c). */
wasi_fd *wasi_get(uint32_t fd, __wasi_rights_t need, __wasi_errno_t *err);
__wasi_errno_t wasi_add(wasi_kind kind, int host, char *path, __wasi_rights_t base,
	__wasi_rights_t inheriting, __wasi_fdflags_t flags, uint8_t filetype, uint32_t *out);
__wasi_errno_t wasi_close(uint32_t fd);
__wasi_errno_t wasi_renumber(uint32_t from, uint32_t to);
int wasi_preopen(const char *host, const char *guest);
void wasi_streams(void);

/* Paths (path.c): `out` is the host path of `path` below directory `dir`. */
__wasi_errno_t wasi_resolve(const wasi_fd *dir, const char *path, uint32_t len,
	int follow_last, char out[PATH_MAX]);
__wasi_errno_t wasi_named(uint32_t fd, __wasi_rights_t need, const char *path, uint32_t len,
	int follow, char out[PATH_MAX]);
__wasi_errno_t wasi_errno(int e);
uint8_t wasi_filetype(unsigned mode);

/* Guest memory: a range the module named, refused unless it lies wholly in its memory. */
#define WASI_MEM(ptr, len) \
	do { if (!wasi_in_memory(runtime, _mem, (uint64_t)(ptr), (uint64_t)(len))) \
		m3ApiTrap(m3Err_trapOutOfBoundsMemoryAccess); } while (0)
int wasi_in_memory(IM3Runtime runtime, void *mem, uint64_t offset, uint64_t len);
void wasi_put_filestat(uint8_t *to, const void *host_stat);

/* Guest memory is little-endian, as WASI lays it out. */
static inline void wasi_put16(uint8_t *to, uint16_t v) { to[0] = (uint8_t)v; to[1] = (uint8_t)(v >> 8); }
static inline void wasi_put32(uint8_t *to, uint32_t v)
{
	for (int i = 0; i < 4; i++)
		to[i] = (uint8_t)(v >> (8 * i));
}
static inline void wasi_put64(uint8_t *to, uint64_t v)
{
	for (int i = 0; i < 8; i++)
		to[i] = (uint8_t)(v >> (8 * i));
}
static inline uint32_t wasi_get32(const uint8_t *at)
{
	return (uint32_t)at[0] | (uint32_t)at[1] << 8 | (uint32_t)at[2] << 16 | (uint32_t)at[3] << 24;
}
static inline uint64_t wasi_get64(const uint8_t *at)
{
	return (uint64_t)wasi_get32(at) | (uint64_t)wasi_get32(at + 4) << 32;
}

/* The bytes at guest offset `off`, once WASI_MEM has held them to its memory. */
#define WASI_AT(off) ((uint8_t *)_mem + (uint32_t)(off))

/* One import linked when the module has it; one it does not import is no fault. */
#define WASI_LINK(module, ns, name, sig, fn) \
	do { M3Result r_ = m3_LinkRawFunctionEx(module, ns, name, sig, fn, wasi_context()); \
		if (r_ && r_ != m3Err_functionLookupFailed) return r_; } while (0)

wasi_ctx *wasi_context(void);
M3Result wasi_link_fd(IM3Module module, const char *ns);
M3Result wasi_link_meta(IM3Module module, const char *ns);
M3Result wasi_link_io(IM3Module module, const char *ns);
__wasi_errno_t wasi_set_times(const char *path, uint64_t atim, uint64_t mtim, uint32_t fst);
M3Result wasi_link_path(IM3Module module, const char *ns);
M3Result wasi_link_open(IM3Module module, const char *ns);
M3Result wasi_link_dir(IM3Module module, const char *ns);
M3Result wasi_link_proc(IM3Module module, const char *ns);
M3Result wasi_link_poll(IM3Module module, const char *ns);
M3Result wasi_link_sock(IM3Module module, const char *ns);

#endif
