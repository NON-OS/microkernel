/*
 * The interface wasm3 command-line program includes, answered by this
 * layer instead of wasm3: the same context fields it sets, and the
 * preopens and environment its `--dir` and `--env` options give.
 */
#ifndef m3_api_wasi_h
#define m3_api_wasi_h

#include "nonos_wasi.h"

typedef wasi_ctx m3_wasi_context_t;

M3Result m3_LinkWASI(IM3Module io_module);
m3_wasi_context_t *m3_GetWasiContext(void);
int m3_wasi_preopen(const char *spec);
int m3_wasi_env(const char *pair);

#endif
