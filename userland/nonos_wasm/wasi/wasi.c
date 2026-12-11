/*
 * The entry of the layer: the context of the run (its arguments, the environment
 * `--env` gave and the exit code), the preopens `--dir` asked for, and the
 * module imports linked. Only preview 1 (`wasi_snapshot_preview1`) is
 * linked: the 2019 `wasi_unstable` lays several structures out otherwise,
 * and a module importing it is refused when it is loaded rather than
 * handed calls that misread its memory.
 */
#define _GNU_SOURCE
#include <string.h>

#include "m3_api_wasi.h"

static wasi_ctx ctx;

wasi_ctx *wasi_context(void)
{
	return &ctx;
}

m3_wasi_context_t *m3_GetWasiContext(void)
{
	return &ctx;
}

int m3_wasi_preopen(const char *spec)
{
	/* HOST, or HOST::GUEST to give it another name inside. */
	char host[PATH_MAX];
	const char *sep = strstr(spec, "::");
	size_t n = sep ? (size_t)(sep - spec) : strlen(spec);
	if (n == 0 || n >= sizeof host)
		return -1;
	memcpy(host, spec, n);
	host[n] = '\0';
	return wasi_preopen(host, sep ? sep + 2 : spec);
}

int m3_wasi_env(const char *pair)
{
	if (!strchr(pair, '=') || pair[0] == '=' || ctx.envc >= WASI_MAX_ENV)
		return -1;
	ctx.env[ctx.envc++] = pair;
	return 0;
}

M3Result m3_LinkWASI(IM3Module module)
{
	static const char ns[] = "wasi_snapshot_preview1";
	static int streams;
	if (!streams) {
		wasi_streams();
		streams = 1;
	}
	M3Result r = wasi_link_fd(module, ns);
	if (!r)
		r = wasi_link_path(module, ns);
	if (!r)
		r = wasi_link_proc(module, ns);
	return r;
}
