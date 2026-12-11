/*
 * The module arguments and environment, clocks, randomness, yielding and
 * leaving. Its environment is only what `--env` gave it, those of never the host.
 */
#define _GNU_SOURCE
#include <errno.h>
#include <sched.h>
#include <string.h>
#include <sys/random.h>
#include <time.h>

#include "nonos_wasi.h"

/* `n` strings into the module: their offsets at `list`, their bytes at `buf`. */
static const void *strings(IM3Runtime runtime, void *_mem, uint64_t *_sp, uint32_t n, const char *const *s)
{
	m3ApiReturnType(uint32_t) m3ApiGetArg(uint32_t, list) m3ApiGetArg(uint32_t, buf)
	uint64_t total = 0;
	for (uint32_t i = 0; i < n; i++)
		total += strlen(s[i]) + 1;
	WASI_MEM(list, (uint64_t)n * 4);
	WASI_MEM(buf, total);
	for (uint32_t i = 0, at = buf; i < n; i++) {
		size_t len = strlen(s[i]) + 1;
		wasi_put32(WASI_AT(list + i * 4), at);
		memcpy(WASI_AT(at), s[i], len);
		at += (uint32_t)len;
	}
	m3ApiReturn(__WASI_ERRNO_SUCCESS);
}

static const void *sizes(IM3Runtime runtime, void *_mem, uint64_t *_sp, uint32_t n, const char *const *s)
{
	m3ApiReturnType(uint32_t) m3ApiGetArg(uint32_t, count) m3ApiGetArg(uint32_t, bytes)
	uint64_t total = 0;
	for (uint32_t i = 0; i < n; i++)
		total += strlen(s[i]) + 1;
	WASI_MEM(count, 4);
	WASI_MEM(bytes, 4);
	if (total > UINT32_MAX)
		m3ApiReturn(__WASI_ERRNO_OVERFLOW);
	wasi_put32(WASI_AT(count), n);
	wasi_put32(WASI_AT(bytes), (uint32_t)total);
	m3ApiReturn(__WASI_ERRNO_SUCCESS);
}

static m3ApiRawFunction(args_get) { (void)_ctx; return strings(runtime, _mem, _sp, wasi_context()->argc, wasi_context()->argv); }
static m3ApiRawFunction(args_sizes_get) { (void)_ctx; return sizes(runtime, _mem, _sp, wasi_context()->argc, wasi_context()->argv); }
static m3ApiRawFunction(environ_get) { (void)_ctx; return strings(runtime, _mem, _sp, wasi_context()->envc, wasi_context()->env); }
static m3ApiRawFunction(environ_sizes_get) { (void)_ctx; return sizes(runtime, _mem, _sp, wasi_context()->envc, wasi_context()->env); }

int wasi_clock(uint32_t id, clockid_t *out)
{
	static const clockid_t ids[] = { CLOCK_REALTIME, CLOCK_MONOTONIC, CLOCK_PROCESS_CPUTIME_ID,
		CLOCK_THREAD_CPUTIME_ID };
	if (id > 3)
		return 0;
	*out = ids[id];
	return 1;
}

static const void *clock_call(IM3Runtime runtime, void *_mem, uint64_t *_sp, int res)
{
	m3ApiReturnType(uint32_t) m3ApiGetArg(uint32_t, id)
	uint64_t precision = 0;
	if (!res) {
		m3ApiGetArg(uint64_t, p)
		precision = p;
	}
	m3ApiGetArg(uint32_t, out)
	clockid_t c;
	struct timespec ts;
	(void)precision;
	WASI_MEM(out, 8);
	if (!wasi_clock(id, &c))
		m3ApiReturn(__WASI_ERRNO_INVAL);
	if ((res ? clock_getres(c, &ts) : clock_gettime(c, &ts)))
		m3ApiReturn(wasi_errno(errno));
	wasi_put64(WASI_AT(out), (uint64_t)ts.tv_sec * 1000000000u + (uint64_t)ts.tv_nsec);
	m3ApiReturn(__WASI_ERRNO_SUCCESS);
}

static m3ApiRawFunction(clock_res_get) { (void)_ctx; return clock_call(runtime, _mem, _sp, 1); }
static m3ApiRawFunction(clock_time_get) { (void)_ctx; return clock_call(runtime, _mem, _sp, 0); }

static m3ApiRawFunction(random_get)
{
	m3ApiReturnType(uint32_t) m3ApiGetArg(uint32_t, buf) m3ApiGetArg(uint32_t, len) (void)_ctx;
	WASI_MEM(buf, len);
	for (uint32_t at = 0; at < len;) {
		ssize_t n = getrandom(WASI_AT(buf + at), len - at, 0);
		if (n < 0 && errno != EINTR)
			m3ApiReturn(wasi_errno(errno));
		at += n > 0 ? (uint32_t)n : 0;
	}
	m3ApiReturn(__WASI_ERRNO_SUCCESS);
}

static m3ApiRawFunction(sched_yield_)
{
	m3ApiReturnType(uint32_t) (void)_ctx; (void)_mem; (void)runtime;
	sched_yield();
	m3ApiReturn(__WASI_ERRNO_SUCCESS);
}

static m3ApiRawFunction(proc_exit)
{
	m3ApiGetArg(uint32_t, code) (void)_ctx; (void)_mem; (void)runtime;
	wasi_context()->exit_code = (int32_t)code;
	m3ApiTrap(m3Err_trapExit);
}

/* The default of a signal is to end the program, as a shell reports it: 128 and its number. */
static m3ApiRawFunction(proc_raise)
{
	m3ApiReturnType(uint32_t) m3ApiGetArg(uint32_t, sig) (void)_ctx; (void)_mem; (void)runtime;
	if (sig == 0 || sig > 30)
		m3ApiReturn(__WASI_ERRNO_INVAL);
	wasi_context()->exit_code = 128 + (int32_t)sig;
	m3ApiTrap(m3Err_trapExit);
}

M3Result wasi_link_proc(IM3Module m, const char *ns)
{
	WASI_LINK(m, ns, "args_get", "i(ii)", &args_get);
	WASI_LINK(m, ns, "args_sizes_get", "i(ii)", &args_sizes_get);
	WASI_LINK(m, ns, "environ_get", "i(ii)", &environ_get);
	WASI_LINK(m, ns, "environ_sizes_get", "i(ii)", &environ_sizes_get);
	WASI_LINK(m, ns, "clock_res_get", "i(ii)", &clock_res_get);
	WASI_LINK(m, ns, "clock_time_get", "i(iIi)", &clock_time_get);
	WASI_LINK(m, ns, "random_get", "i(ii)", &random_get);
	WASI_LINK(m, ns, "sched_yield", "i()", &sched_yield_);
	WASI_LINK(m, ns, "proc_exit", "v(i)", &proc_exit);
	WASI_LINK(m, ns, "proc_raise", "i(i)", &proc_raise);
	return wasi_link_poll(m, ns);
}
