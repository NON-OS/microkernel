/*
 * NONOS service calls: find a service's port by name (MkServiceLookup) and
 * call it (MkIpcCall). The frame formats of the services the library uses
 * are fixed in abi/services.toml.
 */
#include <errno.h>
#include <string.h>
#include "nonos.h"

hidden int __nonos_service_port(const char *name, uint32_t *port)
{
	uint32_t owner = 0;
	long rc = __nonos_trap(MK_SERVICE_LOOKUP, (long)name, strlen(name),
	                       (long)port, (long)&owner, 0, 0);
	return rc == 0 ? 0 : -1;
}

hidden long __nonos_ipc_call(uint32_t port, const void *tx, size_t tx_len,
                             void *rx, size_t rx_len, unsigned long timeout_ms)
{
	return __nonos_trap(MK_IPC_CALL, port, (long)tx, tx_len,
	                    (long)rx, rx_len, timeout_ms);
}

hidden long __nonos_now_mono_ms(void)
{
	long r = __nonos_trap(MK_TIME_MONO, 0, 0, 0, 0, 0, 0);
	return r < 0 ? 0 : r;
}

hidden long __nonos_now_wall_ms(void)
{
	long r = __nonos_trap(MK_TIME_MILLIS, 0, 0, 0, 0, 0, 0);
	return r < 0 ? 0 : r;
}

/* Sleep by waiting on a word nobody else knows: only the timeout ends the
 * wait (the kernel caps one wait at 60 s, so a longer sleep loops). */
hidden void __nonos_sleep_ms(unsigned long ms)
{
	volatile uint32_t word = 0;
	long start = __nonos_now_mono_ms();
	for (;;) {
		long gone = __nonos_now_mono_ms() - start;
		if (gone >= (long)ms) return;
		unsigned long left = ms - gone;
		if (left > 60000) left = 60000;
		__nonos_trap(MK_FUTEX_WAIT, (long)&word, 0, left, 0, 0, 0);
	}
}
